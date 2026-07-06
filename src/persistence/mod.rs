//! Módulo de persistência — repositórios SQLite e armazenamento JSON do mapa de calor.
//!
//! Cada repositório implementa um trait de porta (port) de `application::ports`.
//! As camadas de domínio e aplicação desconhecem completamente SQLite/JSON.

pub mod sqlite_game_repo;
pub mod sqlite_user_repo;
pub mod json_heat_map_repo;
pub mod schema;

pub use sqlite_game_repo::SqliteGameRepository;
pub use sqlite_user_repo::SqliteUserRepository;
pub use json_heat_map_repo::JsonHeatMapRepository;

use rusqlite::Connection;
use anyhow::Result;

/// Abre (ou cria) o banco de dados SQLite e executa as migrações iniciais.
pub fn open_db(path: &str) -> Result<Connection> {
    std::fs::create_dir_all(
        std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new(".")),
    )?;
    let conn = Connection::open(path)?;
    // Habilita WAL para melhor concorrência.
    conn.execute_batch("PRAGMA journal_mode=WAL;")?;
    schema::apply(&conn)?;
    log::info!("[Persistência] Banco de dados aberto em '{}'", path);
    Ok(conn)
}
