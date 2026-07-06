//! Entidade do Jogador.

use crate::domain::{board::Board, fleet::Fleet};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Distingue um jogador humano de um controlado por IA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerKind {
    Human,
    Ai,
}

/// O nível de dificuldade quando o jogador é uma IA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiLevel {
    Noob,
    Player,
    Killer,
    Destroyer,
    TheExperience,
}

impl std::fmt::Display for AiLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            AiLevel::Noob          => "Noob",
            AiLevel::Player        => "Jogador",
            AiLevel::Killer        => "Assassino",
            AiLevel::Destroyer     => "Destruidor",
            AiLevel::TheExperience => "A Experiência",
        };
        write!(f, "{}", name)
    }
}

/// Um jogador em uma sessão de jogo.
///
/// Possui o próprio `Board` (seu próprio grid/tabuleiro) e o rastreador de frota (`Fleet`).
/// Também poderia rastrear um "tabuleiro visível" — o grid inimigo conforme ele o vê (apenas
/// acertos/erros conhecidos, sem posições dos navios).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub name: String,
    pub kind: PlayerKind,
    pub ai_level: Option<AiLevel>,
    /// O tabuleiro próprio do jogador (navios posicionados aqui).
    pub board: Board,
    /// Rastreador de posicionamento da frota.
    pub fleet: Fleet,
}

impl Player {
    pub fn new_human(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            kind: PlayerKind::Human,
            ai_level: None,
            board: Board::new(),
            fleet: Fleet::new(),
        }
    }

    pub fn new_ai(name: impl Into<String>, level: AiLevel) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            kind: PlayerKind::Ai,
            ai_level: Some(level),
            board: Board::new(),
            fleet: Fleet::new(),
        }
    }

    pub fn is_human(&self) -> bool {
        self.kind == PlayerKind::Human
    }

    pub fn is_ai(&self) -> bool {
        self.kind == PlayerKind::Ai
    }

    pub fn fleet_complete(&self) -> bool {
        self.fleet.is_complete()
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_player_is_created_correctly() {
        let p = Player::new_human("Alice");
        assert_eq!(p.name, "Alice");
        assert!(p.is_human());
        assert!(!p.is_ai());
        assert!(p.ai_level.is_none());
    }

    #[test]
    fn ai_player_stores_level() {
        let p = Player::new_ai("Bot", AiLevel::Killer);
        assert!(p.is_ai());
        assert_eq!(p.ai_level, Some(AiLevel::Killer));
    }

    #[test]
    fn new_player_fleet_is_incomplete() {
        let p = Player::new_human("Bob");
        assert!(!p.fleet_complete());
    }
}
