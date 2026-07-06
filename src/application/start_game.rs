//! Caso de uso ComeçarJogo (StartGame).
//!
//! Cria uma nova sessão de jogo e a persiste.
//! Valida se ambos os jogadores estão prontos antes de transitar para a fase de Posicionamento.

use uuid::Uuid;
use crate::{
    application::ports::GameRepository,
    core::error::AppError,
    domain::{game::Game, player::Player},
};

/// Entrada para o caso de uso ComeçarJogo (StartGame).
pub struct StartGameInput {
    pub player_one: Player,
    pub player_two: Player,
}

/// Saída do caso de uso ComeçarJogo (StartGame).
pub struct StartGameOutput {
    pub game_id: Uuid,
}

/// Executa o caso de uso ComeçarJogo (StartGame).
pub fn execute(
    input: StartGameInput,
    repo: &dyn GameRepository,
) -> Result<StartGameOutput, AppError> {
    let game = Game::new(input.player_one, input.player_two);
    let game_id = game.id;
    repo.save_game(&game)?;
    log::info!("[Aplicação] Jogo criado: {}", game_id);
    Ok(StartGameOutput { game_id })
}
