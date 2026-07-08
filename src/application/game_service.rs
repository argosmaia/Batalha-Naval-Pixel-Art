//! GameService — fachada que une casos de uso, IA, barramento de eventos e repositórios.
//!
//! Este é o ponto de entrada principal para as camadas de UI/entrada. Ele possui todo o
//! estado da camada de aplicação e coordena o ciclo de vida completo do jogo.

use std::sync::Arc;
use uuid::Uuid;
use crate::{
    ai::{traits::{AiStrategy, BoardSnapshot}, create_strategy},
    application::{
        attack,
        place_ship,
        ports::{GameRepository, GameNotifier},
    },
    core::{
        error::AppError,
        event::GameEvent,
        event_bus::{EventBus, LoggingEventHandler},
    },
    domain::{
        attack::AttackResult,
        coordinate::Coordinate,
        fleet::{place_ship_on_board, STANDARD_FLEET},
        game::{Game, GamePhase},
        player::{AiLevel, Player},
        ship::{Direction, ShipKind},
    },
};

/// Notificador nulo para casos em que a UI não está conectada (ex: testes).
pub struct NullNotifier;
impl GameNotifier for NullNotifier {
    fn on_attack_result(&self, _: Coordinate, _: AttackResult) {}
    fn on_game_over(&self, _: Uuid) {}
    fn on_phase_changed(&self, _: &str) {}
}

/// O serviço central que orquestra uma sessão de jogo.
pub struct GameService {
    pub game: Game,
    pub bus: EventBus,
    repo: Arc<dyn GameRepository>,
    notifier: Arc<dyn GameNotifier>,
    /// Estratégia de IA para o jogador dois (se controlado por IA).
    ai_strategy: Option<Box<dyn AiStrategy>>,
    /// O snapshot que a IA tem do tabuleiro do oponente (jogador um).
    ai_snapshot: Option<BoardSnapshot>,
}

impl GameService {
    /// Cria uma sessão de jogo Humano vs IA.
    pub fn new_vs_ai(
        human_name: &str,
        ai_level: AiLevel,
        repo: Arc<dyn GameRepository>,
        notifier: Arc<dyn GameNotifier>,
    ) -> Result<Self, AppError> {
        let player_one = Player::new_human(human_name);
        let player_two = Player::new_ai("IA", ai_level);

        let remaining_ships = STANDARD_FLEET.iter().map(|&(k, _)| k).collect();
        let ai_snapshot = Some(BoardSnapshot::new(10, remaining_ships));

        let mut bus = EventBus::new();
        bus.subscribe(Box::new(LoggingEventHandler));

        let game = Game::new(player_one, player_two);
        let game_id = game.id;
        repo.save_game(&game)?;

        log::info!("[ServicoJogo] Criado jogo Humano vs IA {}", game_id);

        Ok(Self {
            game,
            bus,
            repo,
            notifier,
            ai_strategy: Some(create_strategy(ai_level, 10)),
            ai_snapshot,
        })
    }

    /// Cria um jogo Humano vs Humano (local ou em rede).
    pub fn new_vs_human(
        player_one_name: &str,
        player_two_name: &str,
        repo: Arc<dyn GameRepository>,
        notifier: Arc<dyn GameNotifier>,
    ) -> Result<Self, AppError> {
        let p1 = Player::new_human(player_one_name);
        let p2 = Player::new_human(player_two_name);
        let mut bus = EventBus::new();
        bus.subscribe(Box::new(LoggingEventHandler));
        let game = Game::new(p1, p2);
        repo.save_game(&game)?;
        log::info!("[ServicoJogo] Criado jogo Humano vs Humano {}", game.id);
        Ok(Self {
            game,
            bus,
            repo,
            notifier,
            ai_strategy: None,
            ai_snapshot: None,
        })
    }

    // ── Posicionamento ────────────────────────────────────────────────────────

    /// Posiciona um navio para um jogador.
    pub fn place_ship(
        &mut self,
        player_id: Uuid,
        kind: ShipKind,
        origin: Coordinate,
        direction: Direction,
    ) -> Result<(), AppError> {
        place_ship::execute(
            place_ship::PlaceShipInput {
                game_id: self.game.id,
                player_id,
                ship_kind: kind,
                origin,
                direction,
            },
            self.repo.as_ref(),
            &mut self.bus,
        )?;
        // Recarrega o jogo do repositório para manter sincronizado.
        self.game = self.repo.load_game(self.game.id)?;
        Ok(())
    }

    /// Posiciona automaticamente todos os navios de forma aleatória para um jogador (ex: para a IA).
    pub fn auto_place(
        &mut self,
        player_id: Uuid,
        rng: &mut crate::utils::random::Rng,
    ) -> Result<(), AppError> {
        let is_p1 = self.game.player_one.id == player_id;
        let player = if is_p1 { &mut self.game.player_one } else { &mut self.game.player_two };

        for (kind, _) in STANDARD_FLEET {
            let mut placed = false;
            for _ in 0..200 {
                let col = rng.usize_below(10) as u8;
                let row = rng.usize_below(10) as u8;
                let dir = if rng.f32() < 0.5 { Direction::Horizontal } else { Direction::Vertical };
                let origin = Coordinate::new_unchecked(col, row);
                if place_ship_on_board(&mut player.board, &mut player.fleet, kind, origin, dir).is_ok() {
                    placed = true;
                    break;
                }
            }
            if !placed {
                return Err(AppError::InvalidState(format!("Não foi possível posicionar {:?}", kind)));
            }
        }
        self.repo.save_game(&self.game)?;
        Ok(())
    }

    /// Inicia a fase de batalha (ambas as frotas devem estar completas).
    pub fn start_battle(&mut self) -> Result<(), AppError> {
        self.game.start_battle()
            .map_err(|e| AppError::DomainError(e.to_string()))?;
        self.repo.save_game(&self.game)?;
        self.bus.publish(GameEvent::PhaseChanged {
            game_id: self.game.id,
            new_phase: "Battle".into(),
        });
        self.notifier.on_phase_changed("Battle");
        Ok(())
    }

    // ── Batalha ───────────────────────────────────────────────────────────────

    /// Processa um ataque humano na coordenada fornecida.
    pub fn human_attack(&mut self, coordinate: Coordinate) -> Result<AttackResult, AppError> {
        let player_id = self.game.current_player().id;
        let output = attack::execute_attack(
            attack::AttackInput {
                game_id: self.game.id,
                attacker_id: player_id,
                coordinate,
            },
            self.repo.as_ref(),
            &mut self.bus,
            self.notifier.as_ref(),
        )?;
        self.game = self.repo.load_game(self.game.id)?;

        // Atualizar o snapshot da IA com o resultado do ataque do humano na IA.
        if let Some(_snap) = &mut self.ai_snapshot {
            // Humano ataca a IA, portanto o tabuleiro da IA está sendo atacado.
            // Atualizamos o snapshot da IA com o que ela sabe sobre seu PRÓPRIO tabuleiro sendo atingido —
            // mas na verdade a IA precisa de um snapshot do tabuleiro do humano (para os seus próprios ataques).
            // O snapshot da IA rastreia o tabuleiro do humano sob a perspectiva da IA.
            // Em human_attack, a IA não atualiza seu snapshot.
        }

        Ok(output.result)
    }

    /// Executa o radar de um jogador humano.
    pub fn human_radar(&mut self, center: Coordinate) -> Result<crate::domain::radar::RadarResult, AppError> {
        let player_id = self.game.current_player().id;
        let result = attack::execute_radar(
            self.game.id,
            player_id,
            center,
            self.repo.as_ref(),
            &mut self.bus,
        )?;
        self.game = self.repo.load_game(self.game.id)?;
        Ok(result)
    }

    /// Executa o bombardeio de um jogador humano.
    pub fn human_bombardment(&mut self, center: Coordinate) -> Result<crate::domain::bombardment::BombardmentResult, AppError> {
        let player_id = self.game.current_player().id;
        let result = attack::execute_bombardment(
            self.game.id,
            player_id,
            center,
            self.repo.as_ref(),
            &mut self.bus,
            self.notifier.as_ref(),
        )?;
        self.game = self.repo.load_game(self.game.id)?;
        Ok(result)
    }

    /// Executa o turno da IA.
    /// Retorna a coordenada escolhida e o resultado do ataque.
    pub fn ai_turn(&mut self) -> Result<Option<(Coordinate, AttackResult)>, AppError> {
        let ai_strategy = match self.ai_strategy.as_mut() {
            Some(s) => s,
            None => return Ok(None),
        };
        let snapshot = match self.ai_snapshot.as_ref() {
            Some(s) => s,
            None => return Ok(None),
        };

        let coord = ai_strategy.choose_attack(snapshot);
        let player_id = self.game.player_two.id; // A IA é sempre o jogador dois.

        let output = attack::execute_attack(
            attack::AttackInput {
                game_id: self.game.id,
                attacker_id: player_id,
                coordinate: coord,
            },
            self.repo.as_ref(),
            &mut self.bus,
            self.notifier.as_ref(),
        )?;

        // Notifica a IA sobre o resultado e atualiza o snapshot.
        if let (Some(strategy), Some(snap)) = (self.ai_strategy.as_mut(), self.ai_snapshot.as_mut()) {
            strategy.on_result(coord, output.result);
            snap.record(coord, output.result);
        }

        self.game = self.repo.load_game(self.game.id)?;
        Ok(Some((coord, output.result)))
    }

    // ── Consultas ─────────────────────────────────────────────────────────────

    pub fn is_finished(&self) -> bool {
        self.game.is_finished()
    }

    pub fn winner_id(&self) -> Option<Uuid> {
        self.game.winner_id
    }

    pub fn current_phase(&self) -> GamePhase {
        self.game.phase
    }
}
