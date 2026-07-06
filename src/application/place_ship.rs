//! Caso de uso PosicionarNavio (PlaceShip).
//!
//! Valida e aplica o posicionamento de um navio durante a fase de Posicionamento.
//! Emite um evento `ShipPlaced` em caso de sucesso.

use uuid::Uuid;
use crate::{
    application::ports::GameRepository,
    core::{error::AppError, event::GameEvent, event_bus::EventBus},
    domain::{
        coordinate::Coordinate,
        fleet::place_ship_on_board,
        game::GamePhase,
        ship::Direction,
        ship::ShipKind,
    },
};

/// Entrada para o caso de uso PosicionarNavio (PlaceShip).
pub struct PlaceShipInput {
    pub game_id: Uuid,
    pub player_id: Uuid,
    pub ship_kind: ShipKind,
    pub origin: Coordinate,
    pub direction: Direction,
}

/// Executa o caso de uso PosicionarNavio (PlaceShip).
pub fn execute(
    input: PlaceShipInput,
    repo: &dyn GameRepository,
    bus: &mut EventBus,
) -> Result<(), AppError> {
    let mut game = repo.load_game(input.game_id)?;

    if game.phase != GamePhase::Placement {
        return Err(AppError::InvalidState("Não está na fase de posicionamento".into()));
    }

    let player = if game.player_one.id == input.player_id {
        &mut game.player_one
    } else if game.player_two.id == input.player_id {
        &mut game.player_two
    } else {
        return Err(AppError::NotFound(input.player_id.to_string()));
    };

    place_ship_on_board(
        &mut player.board,
        &mut player.fleet,
        input.ship_kind,
        input.origin,
        input.direction,
    ).map_err(|e| AppError::DomainError(e.to_string()))?;

    // Calcula posições para o evento.
    let positions = crate::domain::fleet::compute_positions(
        input.origin,
        input.direction,
        input.ship_kind.size(),
    ).ok_or_else(|| AppError::InvalidState("Fora dos limites".into()))?;

    repo.save_game(&game)?;

    bus.publish(GameEvent::ShipPlaced {
        game_id: input.game_id,
        player_id: input.player_id,
        ship_kind: input.ship_kind,
        positions,
    });

    log::info!(
        "[Aplicação] Navio {:?} posicionado para o jogador {} no jogo {}",
        input.ship_kind, input.player_id, input.game_id
    );
    Ok(())
}
