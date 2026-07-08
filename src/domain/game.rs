//! Agregado Jogo (Game) — a entidade de domínio de nível superior.
//!
//! `Game` une dois jogadores, rastreia a fase, o turno atual e
//! o histórico completo de turnos. Ele impõe invariantes de domínio
//! (ex: ambas as frotas devem estar completas antes do jogo começar).

use crate::{
    core::error::DomainError,
    domain::{
        attack::AttackResult,
        bombardment::Bombardment,
        coordinate::Coordinate,
        player::Player,
        radar::Radar,
        turn::{Turn, TurnAction},
    },
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use log::info;

/// O ciclo de vida de uma sessão de jogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamePhase {
    /// Jogadores ainda estão posicionando seus navios.
    Placement,
    /// Navios posicionados; batalha em andamento.
    Battle,
    /// Um dos lados venceu; o jogo terminou.
    Finished,
}

impl std::fmt::Display for GamePhase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GamePhase::Placement => write!(f, "Posicionamento"),
            GamePhase::Battle    => write!(f, "Batalha"),
            GamePhase::Finished  => write!(f, "Finalizado"),
        }
    }
}

/// Estado completo do jogo (a raiz do agregado).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub player_one: Player,
    pub player_two: Player,
    pub phase: GamePhase,
    /// Índice do jogador ativo atual (0 = player_one, 1 = player_two).
    pub current_player_index: usize,
    pub turn_number: u32,
    pub history: Vec<Turn>,
    pub winner_id: Option<Uuid>,
    pub created_at: chrono::DateTime<chrono::Utc>,

    // Habilidades especiais por jogador
    pub radar_p1: Radar,
    pub radar_p2: Radar,
    pub bombardment_p1: Bombardment,
    pub bombardment_p2: Bombardment,
}

impl Game {
    /// Cria um novo jogo na fase de Posicionamento.
    pub fn new(player_one: Player, player_two: Player) -> Self {
        info!(
            "[Jogo] Jogo criado entre '{}' e '{}'",
            player_one.name, player_two.name
        );
        Self {
            id: Uuid::new_v4(),
            player_one,
            player_two,
            phase: GamePhase::Placement,
            current_player_index: 0,
            turn_number: 0,
            history: Vec::new(),
            winner_id: None,
            created_at: chrono::Utc::now(),
            radar_p1: Radar::new(),
            radar_p2: Radar::new(),
            bombardment_p1: Bombardment::new(),
            bombardment_p2: Bombardment::new(),
        }
    }

    // ── Transições de Fase ───────────────────────────────────────────────────

    /// Move de Posicionamento → Batalha.
    ///
    /// Retorna um erro se alguma frota estiver incompleta.
    pub fn start_battle(&mut self) -> Result<(), DomainError> {
        if self.phase != GamePhase::Placement {
            return Err(DomainError::GameNotStarted);
        }
        if !self.player_one.fleet_complete() || !self.player_two.fleet_complete() {
            return Err(DomainError::InvalidPlacement);
        }
        self.phase = GamePhase::Battle;
        info!("[Jogo] {} — Batalha começou!", self.id);
        Ok(())
    }

    // ── Consultas ─────────────────────────────────────────────────────────────

    pub fn current_player(&self) -> &Player {
        if self.current_player_index == 0 { &self.player_one } else { &self.player_two }
    }

    pub fn opponent_of(&self, player_id: Uuid) -> &Player {
        if self.player_one.id == player_id { &self.player_two } else { &self.player_one }
    }

    pub fn opponent_of_mut(&mut self, player_id: Uuid) -> &mut Player {
        if self.player_one.id == player_id {
            &mut self.player_two
        } else {
            &mut self.player_one
        }
    }

    pub fn is_finished(&self) -> bool {
        self.phase == GamePhase::Finished
    }

    // ── Ataques ───────────────────────────────────────────────────────────────

    /// Processa um ataque normal de `attacker_id` na coordenada `coord`.
    pub fn process_attack(
        &mut self,
        attacker_id: Uuid,
        coord: Coordinate,
    ) -> Result<AttackResult, DomainError> {
        self.validate_battle(attacker_id)?;

        let result = {
            let opponent = self.opponent_of_mut(attacker_id);
            opponent.board.receive_attack(coord)?
        };

        info!(
            "[Jogo] {} — Jogador {:?} atacou {:?}: {}",
            self.id, attacker_id, coord, result
        );

        let mut attack = crate::domain::attack::Attack::new(
            attacker_id,
            self.opponent_of(attacker_id).id,
            coord,
        );
        attack.resolve(result);

        let turn = Turn::new(
            self.turn_number,
            attacker_id,
            TurnAction::NormalAttack(attack),
        );
        self.history.push(turn);

        let hit_something = matches!(result, AttackResult::Hit | AttackResult::Sunk(_));
        self.check_victory_and_advance(attacker_id, hit_something);
        Ok(result)
    }

    // ── Habilidades especiais ─────────────────────────────────────────────────

    pub fn process_radar(
        &mut self,
        player_id: Uuid,
        center: Coordinate,
    ) -> Result<crate::domain::radar::RadarResult, DomainError> {
        self.validate_battle(player_id)?;

        let is_p1 = self.player_one.id == player_id;

        // Divisão de empréstimos (borrow splitting): obtém o radar e o tabuleiro separadamente.
        let result = if is_p1 {
            self.radar_p1
                .scan(center, &self.player_two.board)
                .ok_or(DomainError::AbilityUnavailable)?
        } else {
            self.radar_p2
                .scan(center, &self.player_one.board)
                .ok_or(DomainError::AbilityUnavailable)?
        };

        let turn = Turn::new(self.turn_number, player_id, TurnAction::RadarScan { center });
        self.history.push(turn);
        self.advance_turn();

        Ok(result)
    }

    pub fn process_bombardment(
        &mut self,
        player_id: Uuid,
        center: Coordinate,
    ) -> Result<crate::domain::bombardment::BombardmentResult, DomainError> {
        self.validate_battle(player_id)?;

        let is_p1 = self.player_one.id == player_id;

        let result = if is_p1 {
            let board = &mut self.player_two.board;
            self.bombardment_p1
                .launch(center, board)
                .ok_or(DomainError::AbilityUnavailable)?
        } else {
            let board = &mut self.player_one.board;
            self.bombardment_p2
                .launch(center, board)
                .ok_or(DomainError::AbilityUnavailable)?
        };

        let turn = Turn::new(self.turn_number, player_id, TurnAction::BombardmentLaunch { center });
        self.history.push(turn);

        let hit_something = result.hits.iter().any(|(_, r)| matches!(r, AttackResult::Hit | AttackResult::Sunk(_)));
        self.check_victory_and_advance(player_id, hit_something);
        Ok(result)
    }

    // ── Auxiliares privados ───────────────────────────────────────────────────

    fn validate_battle(&self, player_id: Uuid) -> Result<(), DomainError> {
        if self.phase != GamePhase::Battle {
            return Err(DomainError::GameNotStarted);
        }
        if self.current_player().id != player_id {
            return Err(DomainError::WrongTurn);
        }
        Ok(())
    }

    fn check_victory_and_advance(&mut self, attacker_id: Uuid, hit_something: bool) {
        let opponent_lost = if self.player_one.id == attacker_id {
            self.player_two.board.all_ships_sunk()
        } else {
            self.player_one.board.all_ships_sunk()
        };

        if opponent_lost {
            self.winner_id = Some(attacker_id);
            self.phase = GamePhase::Finished;
            info!("[Jogo] {} — Vencedor: {:?}", self.id, attacker_id);
        } else {
            if hit_something {
                info!("[Jogo] Jogador {:?} acertou e ganhou outra jogada.", attacker_id);
            } else {
                self.advance_turn();
            }
        }
    }

    fn advance_turn(&mut self) {
        self.turn_number += 1;
        self.current_player_index = 1 - self.current_player_index;
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        coordinate::Coordinate,
        fleet::{place_ship_on_board, Fleet, STANDARD_FLEET},
        player::{AiLevel, Player},
        ship::{Direction, ShipKind},
    };

    fn setup_full_game() -> Game {
        let mut p1 = Player::new_human("Alice");
        let mut p2 = Player::new_ai("Bot", AiLevel::Noob);

        // Posiciona cada navio em uma linha diferente para evitar estouro de coluna.
        let mut row = 0u8;
        for (kind, _) in &STANDARD_FLEET {
            place_ship_on_board(&mut p1.board, &mut p1.fleet, *kind, Coordinate::new_unchecked(0, row), Direction::Horizontal).unwrap();
            place_ship_on_board(&mut p2.board, &mut p2.fleet, *kind, Coordinate::new_unchecked(0, row), Direction::Horizontal).unwrap();
            row += 1;
        }

        let mut game = Game::new(p1, p2);
        game.start_battle().unwrap();
        game
    }

    #[test]
    fn game_starts_in_placement_phase() {
        let p1 = Player::new_human("Alice");
        let p2 = Player::new_human("Bob");
        let game = Game::new(p1, p2);
        assert_eq!(game.phase, GamePhase::Placement);
    }

    #[test]
    fn cannot_start_battle_with_incomplete_fleet() {
        let p1 = Player::new_human("Alice");
        let p2 = Player::new_human("Bob");
        let mut game = Game::new(p1, p2);
        assert!(game.start_battle().is_err());
    }

    #[test]
    fn battle_starts_with_complete_fleets() {
        let game = setup_full_game();
        assert_eq!(game.phase, GamePhase::Battle);
    }

    #[test]
    fn wrong_turn_returns_error() {
        let game = setup_full_game();
        let p2_id = game.player_two.id;
        // p1 deve jogar primeiro
        let mut game = game;
        let result = game.process_attack(p2_id, Coordinate::new_unchecked(0, 0));
        assert!(result.is_err());
    }

    #[test]
    fn normal_attack_advances_turn() {
        let mut game = setup_full_game();
        let p1_id = game.player_one.id;
        let p2_id = game.player_two.id;

        game.process_attack(p1_id, Coordinate::new_unchecked(9, 9)).unwrap(); // miss
        assert_eq!(game.current_player().id, p2_id);
    }

    #[test]
    fn normal_attack_hit_grants_extra_turn() {
        let mut game = setup_full_game();
        let p1_id = game.player_one.id;

        // Ataca uma posição onde sabemos que há um navio posicionado em setup_full_game (por exemplo, (0, 0) que é o Destroyer do p2)
        let result = game.process_attack(p1_id, Coordinate::new_unchecked(0, 0)).unwrap();
        assert_eq!(result, AttackResult::Hit);
        // O jogador atual ainda deve ser p1
        assert_eq!(game.current_player().id, p1_id);
    }
}
