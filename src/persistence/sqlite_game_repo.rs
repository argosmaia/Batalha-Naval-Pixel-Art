//! Repositório de jogos em SQLite.
//!
//! Os jogos são serializados como blobs JSON por simplicidade e tolerância a
//! mudanças de versão do esquema. Uma migração futura poderia mudar para um esquema normalizado.

use std::sync::Mutex;
use rusqlite::params;
use uuid::Uuid;
use crate::{
    application::ports::GameRepository,
    core::error::AppError,
    domain::game::Game,
};

pub struct SqliteGameRepository {
    conn: Mutex<rusqlite::Connection>,
}

impl SqliteGameRepository {
    pub fn new(conn: rusqlite::Connection) -> Self {
        Self { conn: Mutex::new(conn) }
    }
}

impl GameRepository for SqliteGameRepository {
    fn save_game(&self, game: &Game) -> Result<(), AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let id = game.id.to_string();
        let data = serde_json::to_string(game)
            .map_err(|e| AppError::Serialization(e.to_string()))?;
        let created_at = game.created_at.to_rfc3339();
        let finished = game.is_finished() as i32;
        conn.execute(
            "INSERT INTO games (id, data, created_at, finished)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET data=?2, finished=?4",
            params![id, data, created_at, finished],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        log::debug!("[Persistência] Jogo salvo {}", id);
        Ok(())
    }

    fn load_game(&self, id: Uuid) -> Result<Game, AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let id_str = id.to_string();
        let data: String = conn.query_row(
            "SELECT data FROM games WHERE id = ?1",
            params![id_str],
            |row| row.get(0),
        ).map_err(|_| AppError::NotFound(id_str.clone()))?;
        let game: Game = serde_json::from_str(&data)
            .map_err(|e| AppError::Serialization(e.to_string()))?;
        log::debug!("[Persistência] Jogo carregado {}", id_str);
        Ok(game)
    }

    fn list_games(&self) -> Result<Vec<Uuid>, AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let mut stmt = conn.prepare("SELECT id FROM games ORDER BY created_at DESC")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let ids = stmt.query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| AppError::Database(e.to_string()))?
            .filter_map(|r| r.ok())
            .filter_map(|s| Uuid::parse_str(&s).ok())
            .collect();
        Ok(ids)
    }

    fn delete_game(&self, id: Uuid) -> Result<(), AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        conn.execute("DELETE FROM games WHERE id = ?1", params![id.to_string()])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::{
            game::Game,
            player::{AiLevel, Player},
        },
        persistence::schema,
    };

    fn in_memory_repo() -> SqliteGameRepository {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        schema::apply(&conn).unwrap();
        SqliteGameRepository::new(conn)
    }

    fn make_game() -> Game {
        let p1 = Player::new_human("Alice");
        let p2 = Player::new_ai("Bot", AiLevel::Noob);
        Game::new(p1, p2)
    }

    #[test]
    fn save_and_load_round_trip() {
        let repo = in_memory_repo();
        let game = make_game();
        let id = game.id;
        repo.save_game(&game).unwrap();
        let loaded = repo.load_game(id).unwrap();
        assert_eq!(loaded.id, id);
        assert_eq!(loaded.player_one.name, "Alice");
    }

    #[test]
    fn list_games_returns_saved_ids() {
        let repo = in_memory_repo();
        let g1 = make_game();
        let g2 = make_game();
        repo.save_game(&g1).unwrap();
        repo.save_game(&g2).unwrap();
        let ids = repo.list_games().unwrap();
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&g1.id));
        assert!(ids.contains(&g2.id));
    }

    #[test]
    fn delete_removes_game() {
        let repo = in_memory_repo();
        let game = make_game();
        let id = game.id;
        repo.save_game(&game).unwrap();
        repo.delete_game(id).unwrap();
        assert!(repo.load_game(id).is_err());
    }
}
