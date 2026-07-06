//! Habilidade especial de Bombardeio.
//!
//! O bombardeio atinge um padrão em forma de cruz (centro + 4 vizinhos ortogonais)
//! em um único turno. Usos limitados por jogo.

use crate::{
    core::error::DomainError,
    domain::{attack::AttackResult, board::Board, coordinate::Coordinate},
};
use serde::{Deserialize, Serialize};

pub const BOMBARDMENT_USES_PER_GAME: u8 = 2;

/// O resultado de um bombardeio.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BombardmentResult {
    pub center: Coordinate,
    pub hits: Vec<(Coordinate, AttackResult)>,
}

/// Gerencia os usos do bombardeio de um jogador.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bombardment {
    uses_remaining: u8,
}

impl Bombardment {
    pub fn new() -> Self {
        Self { uses_remaining: BOMBARDMENT_USES_PER_GAME }
    }

    pub fn uses_remaining(&self) -> u8 {
        self.uses_remaining
    }

    pub fn is_available(&self) -> bool {
        self.uses_remaining > 0
    }

    /// Lança um bombardeio centrado no centro (`center`) no tabuleiro inimigo (`enemy_board`).
    ///
    /// Ataca o centro e todos os 4 vizinhos ortogonais.
    /// Células que já foram atacadas são ignoradas (não gera erro).
    /// Retorna `None` se não restarem usos.
    pub fn launch(
        &mut self,
        center: Coordinate,
        enemy_board: &mut Board,
    ) -> Option<BombardmentResult> {
        if !self.is_available() {
            return None;
        }
        self.uses_remaining -= 1;

        let mut targets = vec![center];
        targets.extend(center.neighbors());

        let mut hits = Vec::new();
        for coord in targets {
            // Ignora silenciosamente células já atacadas.
            match enemy_board.receive_attack(coord) {
                Ok(result) => hits.push((coord, result)),
                Err(DomainError::CellAlreadyAttacked(_, _)) => {}
                Err(_) => {}
            }
        }

        Some(BombardmentResult { center, hits })
    }
}

impl Default for Bombardment {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        board::Board, coordinate::Coordinate,
        fleet::{place_ship_on_board, Fleet},
        ship::{Direction, ShipKind},
    };

    #[test]
    fn bombardment_starts_with_correct_uses() {
        let b = Bombardment::new();
        assert_eq!(b.uses_remaining(), BOMBARDMENT_USES_PER_GAME);
    }

    #[test]
    fn bombardment_hits_multiple_cells() {
        let mut b = Bombardment::new();
        let mut board = Board::new();
        let mut fleet = Fleet::new();
        place_ship_on_board(
            &mut board, &mut fleet,
            ShipKind::Carrier,
            Coordinate::new_unchecked(3, 5),
            Direction::Horizontal,
        ).unwrap();

        let result = b.launch(Coordinate::new_unchecked(5, 5), &mut board).unwrap();
        // Centro + 4 vizinhos (alguns podem ser fora dos limites nas bordas)
        assert!(!result.hits.is_empty());
    }

    #[test]
    fn bombardment_returns_none_when_exhausted() {
        let mut b = Bombardment::new();
        let mut board = Board::new();
        for _ in 0..BOMBARDMENT_USES_PER_GAME {
            b.launch(Coordinate::new_unchecked(0, 0), &mut board);
        }
        assert!(b.launch(Coordinate::new_unchecked(5, 5), &mut board).is_none());
    }
}
