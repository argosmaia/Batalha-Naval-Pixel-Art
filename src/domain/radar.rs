//! Habilidade especial de Radar.
//!
//! O radar revela se há algum navio presente em uma área 3×3 ao redor da
//! coordenada escolhida, sem revelar as posições exatas. Cada jogador ganha
//! um número limitado de usos de radar por jogo.

use crate::domain::{board::Board, coordinate::Coordinate};
use serde::{Deserialize, Serialize};

/// Configuração para a habilidade do radar.
pub const RADAR_USES_PER_GAME: u8 = 3;
pub const RADAR_RADIUS: u8 = 1; // Área 3×3

/// O resultado de um escaneamento de radar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarResult {
    pub center: Coordinate,
    /// Coordenadas dentro da área escaneada onde um navio foi detectado.
    pub ship_detected: bool,
    /// Células ao alcance (para fins de exibição).
    pub scanned_area: Vec<Coordinate>,
}

/// Gerencia os usos de radar de um jogador.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Radar {
    uses_remaining: u8,
}

impl Radar {
    pub fn new() -> Self {
        Self { uses_remaining: RADAR_USES_PER_GAME }
    }

    pub fn uses_remaining(&self) -> u8 {
        self.uses_remaining
    }

    pub fn is_available(&self) -> bool {
        self.uses_remaining > 0
    }

    /// Escaneia o tabuleiro inimigo ao redor do centro (`center`).
    ///
    /// Retorna o resultado ou `None` se não restarem usos.
    pub fn scan(&mut self, center: Coordinate, enemy_board: &Board) -> Option<RadarResult> {
        if !self.is_available() {
            return None;
        }
        self.uses_remaining -= 1;

        let scanned_area = center.area(RADAR_RADIUS);
        let ship_detected = scanned_area
            .iter()
            .any(|&c| enemy_board.cell(c) == crate::domain::board::CellState::Ship);

        Some(RadarResult { center, ship_detected, scanned_area })
    }
}

impl Default for Radar {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        board::Board,
        coordinate::Coordinate,
        fleet::place_ship_on_board,
        fleet::Fleet,
        ship::{Direction, ShipKind},
    };

    #[test]
    fn radar_starts_with_three_uses() {
        let radar = Radar::new();
        assert_eq!(radar.uses_remaining(), RADAR_USES_PER_GAME);
    }

    #[test]
    fn radar_detects_ship_in_area() {
        let mut radar = Radar::new();
        let mut board = Board::new();
        let mut fleet = Fleet::new();
        place_ship_on_board(
            &mut board, &mut fleet,
            ShipKind::Destroyer,
            Coordinate::new_unchecked(5, 5),
            Direction::Horizontal,
        ).unwrap();

        let result = radar.scan(Coordinate::new_unchecked(5, 5), &board).unwrap();
        assert!(result.ship_detected);
    }

    #[test]
    fn radar_returns_none_after_uses_exhausted() {
        let mut radar = Radar::new();
        let board = Board::new();
        for _ in 0..RADAR_USES_PER_GAME {
            radar.scan(Coordinate::new_unchecked(0, 0), &board);
        }
        assert!(radar.scan(Coordinate::new_unchecked(0, 0), &board).is_none());
    }
}
