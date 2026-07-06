//! Esquema do banco de dados — cria tabelas caso não existam.

use rusqlite::{Connection, Result};

/// Aplica todas as migrações DDL (idempotente).
pub fn apply(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS games (
            id          TEXT PRIMARY KEY,
            data        TEXT NOT NULL,
            created_at  TEXT NOT NULL,
            finished    INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS users (
            id              TEXT PRIMARY KEY,
            name            TEXT NOT NULL UNIQUE,
            password_hash   TEXT NOT NULL,
            wins            INTEGER NOT NULL DEFAULT 0,
            losses          INTEGER NOT NULL DEFAULT 0,
            created_at      TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS replays (
            id          TEXT PRIMARY KEY,
            game_id     TEXT NOT NULL,
            data        TEXT NOT NULL,
            created_at  TEXT NOT NULL
        );
    ")?;
    log::debug!("[Persistência] Esquema do banco de dados aplicado");
    Ok(())
}
