//! Repositório de usuários em SQLite.
//!
//! As senhas **nunca** são armazenadas em texto plano.
//! O Argon2id é usado para o hashing — um algoritmo complexo em memória (memory-hard)
//! que resiste a ataques de força bruta e GPU, mesmo se o banco de dados for vazado.

use std::sync::Mutex;
use rusqlite::params;
use uuid::Uuid;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use crate::{
    application::ports::UserRepository,
    core::error::AppError,
    domain::player::Player,
};

pub struct SqliteUserRepository {
    conn: Mutex<rusqlite::Connection>,
}

impl SqliteUserRepository {
    pub fn new(conn: rusqlite::Connection) -> Self {
        Self { conn: Mutex::new(conn) }
    }

    fn hash_password(password: &str) -> Result<String, AppError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        argon2.hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::Internal(format!("Erro de hash: {}", e)))
    }

    fn verify_password_hash(password: &str, hash: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(hash) else { return false; };
        Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok()
    }
}

impl UserRepository for SqliteUserRepository {
    fn create_user(&self, name: &str, password: &str) -> Result<Uuid, AppError> {
        let id = Uuid::new_v4();
        let hash = Self::hash_password(password)?;
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let created_at = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO users (id, name, password_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id.to_string(), name, hash, created_at],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        log::info!("[Persistência] Usuário '{}' criado ({})", name, id);
        Ok(id)
    }

    fn find_by_name(&self, name: &str) -> Result<Option<Player>, AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let result = conn.query_row(
            "SELECT id, name FROM users WHERE name = ?1",
            params![name],
            |row| {
                let id_str: String = row.get(0)?;
                let name: String = row.get(1)?;
                Ok((id_str, name))
            },
        );
        match result {
            Ok((id_str, name)) => {
                let id = Uuid::parse_str(&id_str)
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                let mut player = Player::new_human(&name);
                player.id = id;
                Ok(Some(player))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    fn verify_password(&self, name: &str, password: &str) -> Result<bool, AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let result = conn.query_row(
            "SELECT password_hash FROM users WHERE name = ?1",
            params![name],
            |row| row.get::<_, String>(0),
        );
        match result {
            Ok(hash) => Ok(Self::verify_password_hash(password, &hash)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(false),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    fn update_stats(&self, player_id: Uuid, won: bool) -> Result<(), AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let sql = if won {
            "UPDATE users SET wins = wins + 1 WHERE id = ?1"
        } else {
            "UPDATE users SET losses = losses + 1 WHERE id = ?1"
        };
        conn.execute(sql, params![player_id.to_string()])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    fn ranking(&self) -> Result<Vec<(String, u32, u32)>, AppError> {
        let conn = self.conn.lock().map_err(|_| AppError::Internal("trava corrompida".into()))?;
        let mut stmt = conn.prepare(
            "SELECT name, wins, losses FROM users ORDER BY wins DESC, losses ASC"
        ).map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?, row.get::<_, u32>(2)?))
        }).map_err(|e| AppError::Database(e.to_string()))?
          .filter_map(|r| r.ok())
          .collect();
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::schema;

    fn in_memory_repo() -> SqliteUserRepository {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        schema::apply(&conn).unwrap();
        SqliteUserRepository::new(conn)
    }

    #[test]
    fn create_and_find_user() {
        let repo = in_memory_repo();
        repo.create_user("alice", "s3cr3t").unwrap();
        let player = repo.find_by_name("alice").unwrap();
        assert!(player.is_some());
        assert_eq!(player.unwrap().name, "alice");
    }

    #[test]
    fn verify_correct_password() {
        let repo = in_memory_repo();
        repo.create_user("bob", "mypassword").unwrap();
        assert!(repo.verify_password("bob", "mypassword").unwrap());
        assert!(!repo.verify_password("bob", "wrongpass").unwrap());
    }

    #[test]
    fn ranking_is_sorted_by_wins() {
        let repo = in_memory_repo();
        let alice = repo.create_user("alice", "pass").unwrap();
        let bob = repo.create_user("bob", "pass").unwrap();
        repo.update_stats(alice, true).unwrap();
        repo.update_stats(alice, true).unwrap();
        repo.update_stats(bob, true).unwrap();
        let ranking = repo.ranking().unwrap();
        assert_eq!(ranking[0].0, "alice");
    }
}
