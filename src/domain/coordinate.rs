//! `Coordinate` – objeto de valor que representa a posição de uma célula no tabuleiro.
//!
//! Uma coordenada é imutável após a criação. Todos os construtores validam limites.
//! O tabuleiro é sempre 10×10 (Batalha Naval padrão), portanto os valores válidos são de 0 a 9.

use crate::core::error::DomainError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Constante de tamanho do tabuleiro (Batalha Naval padrão: 10×10, mas estendido para 20x20).
pub const BOARD_SIZE: u8 = 20;

/// Uma posição imutável (coluna, linha) em um tabuleiro 10×10.
///
/// Tanto `col` quanto `row` estão na faixa `[0, BOARD_SIZE)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Coordinate {
    col: u8,
    row: u8,
}

impl Coordinate {
    /// Cria uma coordenada, retornando erro se estiver fora dos limites.
    pub fn new(col: u8, row: u8) -> Result<Self, DomainError> {
        if col >= BOARD_SIZE || row >= BOARD_SIZE {
            Err(DomainError::InvalidCoordinate(col, row))
        } else {
            Ok(Self { col, row })
        }
    }

    /// Cria uma coordenada sem checagem de limites.
    ///
    /// # Safety
    /// O chamador deve garantir que `col < BOARD_SIZE` e `row < BOARD_SIZE`.
    pub fn new_unchecked(col: u8, row: u8) -> Self {
        debug_assert!(col < BOARD_SIZE && row < BOARD_SIZE);
        Self { col, row }
    }

    pub fn col(&self) -> u8 { self.col }
    pub fn row(&self) -> u8 { self.row }

    /// Retorna todas as coordenadas adjacentes (4 direções) a `self`.
    pub fn neighbors(&self) -> Vec<Coordinate> {
        let mut result = Vec::with_capacity(4);
        if self.col > 0 { result.push(Coordinate::new_unchecked(self.col - 1, self.row)); }
        if self.col + 1 < BOARD_SIZE { result.push(Coordinate::new_unchecked(self.col + 1, self.row)); }
        if self.row > 0 { result.push(Coordinate::new_unchecked(self.col, self.row - 1)); }
        if self.row + 1 < BOARD_SIZE { result.push(Coordinate::new_unchecked(self.col, self.row + 1)); }
        result
    }

    /// Todas as coordenadas em um raio quadrado ao redor de `self` (para radar).
    pub fn area(&self, radius: u8) -> Vec<Coordinate> {
        let mut result = Vec::new();
        let r = radius as i16;
        for dc in -r..=r {
            for dr in -r..=r {
                let nc = self.col as i16 + dc;
                let nr = self.row as i16 + dr;
                if nc >= 0 && nc < BOARD_SIZE as i16 && nr >= 0 && nr < BOARD_SIZE as i16 {
                    result.push(Coordinate::new_unchecked(nc as u8, nr as u8));
                }
            }
        }
        result
    }

    /// Distância de Manhattan até outra coordenada.
    pub fn manhattan_distance(&self, other: &Coordinate) -> u8 {
        self.col.abs_diff(other.col) + self.row.abs_diff(other.row)
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Formato amigável: A1 … J10
        let col_letter = (b'A' + self.col) as char;
        write!(f, "{}{}", col_letter, self.row + 1)
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_coordinate_is_created() {
        let c = Coordinate::new(0, 0).unwrap();
        assert_eq!(c.col(), 0);
        assert_eq!(c.row(), 0);
    }

    #[test]
    fn out_of_bounds_returns_error() {
        assert!(Coordinate::new(BOARD_SIZE, 0).is_err());
        assert!(Coordinate::new(0, BOARD_SIZE).is_err());
        assert!(Coordinate::new(BOARD_SIZE, BOARD_SIZE).is_err());
    }

    #[test]
    fn neighbors_of_corner_are_two() {
        let c = Coordinate::new_unchecked(0, 0);
        assert_eq!(c.neighbors().len(), 2);
    }

    #[test]
    fn neighbors_of_center_are_four() {
        let c = Coordinate::new_unchecked(5, 5);
        assert_eq!(c.neighbors().len(), 4);
    }

    #[test]
    fn display_format_is_correct() {
        let c = Coordinate::new_unchecked(0, 0);
        assert_eq!(c.to_string(), "A1");
        let c = Coordinate::new_unchecked(9, 9);
        assert_eq!(c.to_string(), "J10");
    }

    #[test]
    fn manhattan_distance_is_correct() {
        let a = Coordinate::new_unchecked(0, 0);
        let b = Coordinate::new_unchecked(3, 4);
        assert_eq!(a.manhattan_distance(&b), 7);
    }

    #[test]
    fn area_radius_1_has_nine_cells_in_center() {
        let c = Coordinate::new_unchecked(5, 5);
        assert_eq!(c.area(1).len(), 9);
    }
}
