//! Entidade Frota (Fleet) — a coleção de navios pertencentes a um jogador.

use crate::{
    core::error::DomainError,
    domain::{board::Board, coordinate::Coordinate, ship::{Direction, Ship, ShipKind}},
};
use serde::{Deserialize, Serialize};

/// O conjunto padrão de navios para um jogador (5 navios no total).
pub const STANDARD_FLEET: [(ShipKind, u8); 5] = [
    (ShipKind::Carrier,    5),
    (ShipKind::Battleship, 4),
    (ShipKind::Cruiser,    3),
    (ShipKind::Submarine,  3),
    (ShipKind::Destroyer,  2),
];

/// Rastreia quais tipos de navio já foram posicionados.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fleet {
    placed: Vec<ShipKind>,
}

impl Fleet {
    pub fn new() -> Self {
        Self { placed: Vec::new() }
    }

    /// Retorna `true` se todos os 5 tipos padrão de navio foram posicionados.
    pub fn is_complete(&self) -> bool {
        for (kind, _) in &STANDARD_FLEET {
            if !self.placed.contains(kind) {
                return false;
            }
        }
        true
    }

    /// Registra um tipo de navio como posicionado.
    pub fn register_placed(&mut self, kind: ShipKind) -> Result<(), DomainError> {
        if self.placed.contains(&kind) {
            return Err(DomainError::FleetComplete);
        }
        self.placed.push(kind);
        Ok(())
    }

    /// Quais navios ainda precisam ser posicionados.
    pub fn remaining_to_place(&self) -> Vec<ShipKind> {
        STANDARD_FLEET
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| !self.placed.contains(k))
            .collect()
    }

    pub fn placed_kinds(&self) -> &[ShipKind] {
        &self.placed
    }
}

impl Default for Fleet {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Auxiliar de Posicionamento ───────────────────────────────────────────────

/// Calcula as células que um navio de tamanho `size` ocuparia a partir da origem (`origin`)
/// na direção (`direction`) especificada.
///
/// Retorna `None` se qualquer célula estiver fora dos limites.
pub fn compute_positions(
    origin: Coordinate,
    direction: Direction,
    size: u8,
) -> Option<Vec<Coordinate>> {
    let mut positions = Vec::with_capacity(size as usize);
    for i in 0..size {
        let (col, row) = match direction {
            Direction::Horizontal => (origin.col() + i, origin.row()),
            Direction::Vertical   => (origin.col(), origin.row() + i),
        };
        let coord = Coordinate::new(col, row).ok()?;
        positions.push(coord);
    }
    Some(positions)
}

/// Cria um navio (`Ship`) a partir de uma origem e direção e o posiciona no tabuleiro (`Board`).
pub fn place_ship_on_board(
    board: &mut Board,
    fleet: &mut Fleet,
    kind: ShipKind,
    origin: Coordinate,
    direction: Direction,
) -> Result<(), DomainError> {
    let positions =
        compute_positions(origin, direction, kind.size()).ok_or(DomainError::InvalidPlacement)?;
    let ship = Ship::new(kind, positions);
    board.place_ship(ship)?;
    fleet.register_placed(kind)?;
    Ok(())
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_fleet_is_not_complete() {
        let fleet = Fleet::new();
        assert!(!fleet.is_complete());
    }

    #[test]
    fn fleet_becomes_complete_after_all_placements() {
        let mut fleet = Fleet::new();
        for (kind, _) in &STANDARD_FLEET {
            fleet.register_placed(*kind).unwrap();
        }
        assert!(fleet.is_complete());
    }

    #[test]
    fn duplicate_registration_returns_error() {
        let mut fleet = Fleet::new();
        fleet.register_placed(ShipKind::Carrier).unwrap();
        assert!(fleet.register_placed(ShipKind::Carrier).is_err());
    }

    #[test]
    fn compute_positions_horizontal() {
        let origin = Coordinate::new_unchecked(0, 0);
        let positions = compute_positions(origin, Direction::Horizontal, 4).unwrap();
        assert_eq!(positions.len(), 4);
        assert_eq!(positions[3].col(), 3);
        assert_eq!(positions[3].row(), 0);
    }

    #[test]
    fn compute_positions_out_of_bounds_returns_none() {
        let size = crate::domain::coordinate::BOARD_SIZE;
        let origin = Coordinate::new_unchecked(size - 2, 0);
        let result = compute_positions(origin, Direction::Horizontal, 4);
        assert!(result.is_none());
    }

    #[test]
    fn place_ship_on_board_registers_in_fleet() {
        let mut board = Board::new();
        let mut fleet = Fleet::new();
        let origin = Coordinate::new_unchecked(0, 0);
        place_ship_on_board(&mut board, &mut fleet, ShipKind::Destroyer, origin, Direction::Horizontal).unwrap();
        assert!(fleet.placed_kinds().contains(&ShipKind::Destroyer));
    }
}
