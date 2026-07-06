//! Caso de uso Atacar (Attack) — gerencia ataques normais, radar e bombardeio.
//!
//! Orquestra: mutação de domínio → emissão de eventos → persistência → notificação.

use uuid::Uuid;
use crate::{
    application::ports::{GameRepository, GameNotifier},
    core::{error::AppError, event::GameEvent, event_bus::EventBus},
    domain::{attack::AttackResult, coordinate::Coordinate},
};

/// Entrada para um ataque normal.
pub struct AttackInput {
    pub game_id: Uuid,
    pub attacker_id: Uuid,
    pub coordinate: Coordinate,
}

/// Saída de um ataque normal.
pub struct AttackOutput {
    pub result: AttackResult,
    pub game_over: bool,
    pub winner_id: Option<Uuid>,
}

/// Executa um ataque normal.
pub fn execute_attack(
    input: AttackInput,
    repo: &dyn GameRepository,
    bus: &mut EventBus,
    notifier: &dyn GameNotifier,
) -> Result<AttackOutput, AppError> {
    let mut game = repo.load_game(input.game_id)?;

    let result = game.process_attack(input.attacker_id, input.coordinate)
        .map_err(|e| AppError::DomainError(e.to_string()))?;

    let target_id = if game.player_one.id == input.attacker_id {
        game.player_two.id
    } else {
        game.player_one.id
    };

    // Emite eventos detalhados.
    bus.publish(GameEvent::ShotFired {
        game_id: input.game_id,
        attacker_id: input.attacker_id,
        target_id,
        coordinate: input.coordinate,
    });

    match result {
        AttackResult::Miss => {
            bus.publish(GameEvent::Miss {
                game_id: input.game_id,
                attacker_id: input.attacker_id,
                target_id,
                coordinate: input.coordinate,
            });
        }
        AttackResult::Hit => {
            bus.publish(GameEvent::Hit {
                game_id: input.game_id,
                attacker_id: input.attacker_id,
                target_id,
                coordinate: input.coordinate,
                result,
            });
        }
        AttackResult::Sunk(kind) => {
            bus.publish(GameEvent::Hit {
                game_id: input.game_id,
                attacker_id: input.attacker_id,
                target_id,
                coordinate: input.coordinate,
                result,
            });
            bus.publish(GameEvent::ShipSunk {
                game_id: input.game_id,
                player_id: target_id,
                ship_kind: kind,
            });
        }
    }

    let game_over = game.is_finished();
    let winner_id = game.winner_id;

    if game_over {
        if let Some(winner) = winner_id {
            bus.publish(GameEvent::Victory {
                game_id: input.game_id,
                winner_id: winner,
            });
            let loser_id = if game.player_one.id == winner {
                game.player_two.id
            } else {
                game.player_one.id
            };
            bus.publish(GameEvent::Defeat {
                game_id: input.game_id,
                loser_id,
            });
            notifier.on_game_over(winner);
        }
    }

    notifier.on_attack_result(input.coordinate, result);
    repo.save_game(&game)?;

    Ok(AttackOutput { result, game_over, winner_id })
}

/// Executa a habilidade especial de escaneamento de radar.
pub fn execute_radar(
    game_id: Uuid,
    player_id: Uuid,
    center: Coordinate,
    repo: &dyn GameRepository,
    bus: &mut EventBus,
) -> Result<crate::domain::radar::RadarResult, AppError> {
    let mut game = repo.load_game(game_id)?;

    let result = game.process_radar(player_id, center)
        .map_err(|e| AppError::DomainError(e.to_string()))?;

    bus.publish(GameEvent::RadarUsed {
        game_id,
        player_id,
        center,
        revealed: result.scanned_area.clone(),
    });

    repo.save_game(&game)?;
    Ok(result)
}

/// Executa a habilidade especial de bombardeio.
pub fn execute_bombardment(
    game_id: Uuid,
    player_id: Uuid,
    center: Coordinate,
    repo: &dyn GameRepository,
    bus: &mut EventBus,
    notifier: &dyn GameNotifier,
) -> Result<crate::domain::bombardment::BombardmentResult, AppError> {
    let mut game = repo.load_game(game_id)?;

    let result = game.process_bombardment(player_id, center)
        .map_err(|e| AppError::DomainError(e.to_string()))?;

    let affected: Vec<_> = result.hits.iter()
        .map(|&(coord, r)| (coord, r))
        .collect();

    bus.publish(GameEvent::BombardmentUsed {
        game_id,
        player_id,
        center,
        affected,
    });

    if game.is_finished() {
        if let Some(winner) = game.winner_id {
            bus.publish(GameEvent::Victory { game_id, winner_id: winner });
            notifier.on_game_over(winner);
        }
    }

    repo.save_game(&game)?;
    Ok(result)
}
