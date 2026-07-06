//! Traits de portas (Hexagonal Architecture — portas ativas/driving e passivas/driven).
//!
//! Estes traits definem a fronteira entre a camada de aplicação e
//! o mundo externo (persistência, renderização, áudio). As implementações
//! concretas vivem em seus respectivos módulos e são injetadas
//! na inicialização.

use crate::{
    core::error::AppError,
    domain::{
        attack::AttackResult,
        coordinate::Coordinate,
        game::Game,
        player::Player,
    },
};
use uuid::Uuid;

// ── Portas Passivas (secundárias / output / driven ports) ─────────────────────

/// Porta de persistência para as sessões de jogo.
pub trait GameRepository: Send + Sync {
    fn save_game(&self, game: &Game) -> Result<(), AppError>;
    fn load_game(&self, id: Uuid) -> Result<Game, AppError>;
    fn list_games(&self) -> Result<Vec<Uuid>, AppError>;
    fn delete_game(&self, id: Uuid) -> Result<(), AppError>;
}

/// Porta de persistência para perfis de usuário.
pub trait UserRepository: Send + Sync {
    fn create_user(&self, name: &str, password_hash: &str) -> Result<Uuid, AppError>;
    fn find_by_name(&self, name: &str) -> Result<Option<Player>, AppError>;
    fn verify_password(&self, name: &str, password: &str) -> Result<bool, AppError>;
    fn update_stats(&self, player_id: Uuid, won: bool) -> Result<(), AppError>;
    fn ranking(&self) -> Result<Vec<(String, u32, u32)>, AppError>; // (nome, vitórias, derrotas)
}

/// Persistência do mapa de calor (heat-map) para a IA adaptativa.
pub trait HeatMapRepository: Send + Sync {
    fn load(&self, opponent_id: Uuid) -> Result<Vec<Vec<f32>>, AppError>;
    fn save(&self, opponent_id: Uuid, map: &[Vec<f32>]) -> Result<(), AppError>;
}

// ── Portas Ativas (primárias / input / driving ports) ─────────────────────────

/// Porta de notificação de saída — a aplicação informa à UI sobre eventos.
/// Implementado pela camada de UI/renderizador.
pub trait GameNotifier: Send + Sync {
    fn on_attack_result(&self, coord: Coordinate, result: AttackResult);
    fn on_game_over(&self, winner_id: Uuid);
    fn on_phase_changed(&self, phase: &str);
}
