//! Entidade Tabuleiro (Board).
//!
//! O `Board` é a grade 10×10 que pertence a um jogador.
//! Ele sabe quais células têm navios, quais foram atacadas e qual
//! foi o resultado. O tabuleiro em si **não** sabe nada sobre
//! renderização — apenas mantém o estado puro.

use crate::{
    core::error::DomainError,
    domain::{
        attack::AttackResult,
        coordinate::{Coordinate, BOARD_SIZE},
        ship::{Ship, ShipKind},
    },
};
use serde::{Deserialize, Serialize};

/// O estado de uma única célula no tabuleiro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CellState {
    /// Água intocada.
    Empty,
    /// Ocupada por um navio, ainda não atacada.
    Ship,
    /// Atacada e errou (água).
    Missed,
    /// Atacada e atingiu um navio.
    Hit,
}

/// Uma grade de células configurável (por padrão 10x10).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    size: u8,
    /// Array linear, indexado como `cells[row * size + col]`.
    cells: Vec<CellState>,
    /// Navios posicionados neste tabuleiro.
    ships: Vec<Ship>,
}

impl Board {
    /// Cria um tabuleiro de tamanho padrão (10x10).
    pub fn new() -> Self {
        Self::new_with_size(10)
    }

    /// Cria um tabuleiro com tamanho customizado.
    pub fn new_with_size(size: u8) -> Self {
        Self {
            size,
            cells: vec![CellState::Empty; (size as usize) * (size as usize)],
            ships: Vec::new(),
        }
    }

    /// Retorna o tamanho do tabuleiro.
    pub fn size(&self) -> u8 {
        self.size
    }

    // ── Acessores de Células ──────────────────────────────────────────────────

    fn index(&self, coord: Coordinate) -> usize {
        coord.row() as usize * self.size as usize + coord.col() as usize
    }

    pub fn cell(&self, coord: Coordinate) -> CellState {
        self.cells[self.index(coord)]
    }

    fn set_cell(&mut self, coord: Coordinate, state: CellState) {
        let idx = self.index(coord);
        self.cells[idx] = state;
    }

    // ── Posicionamento ────────────────────────────────────────────────────────

    /// Posiciona um navio no tabuleiro.
    ///
    /// Retorna um erro se alguma posição já estiver ocupada ou fora dos limites.
    pub fn place_ship(&mut self, ship: Ship) -> Result<(), DomainError> {
        for &pos in ship.positions() {
            if pos.col() >= self.size || pos.row() >= self.size {
                return Err(DomainError::InvalidCoordinate(pos.col(), pos.row()));
            }
            match self.cell(pos) {
                CellState::Ship => return Err(DomainError::ShipOverlap),
                CellState::Empty => {}
                _ => return Err(DomainError::InvalidPlacement),
            }
        }
        for &pos in ship.positions() {
            self.set_cell(pos, CellState::Ship);
        }
        self.ships.push(ship);
        Ok(())
    }

    // ── Ataque ────────────────────────────────────────────────────────────────

    /// Recebe um ataque na coordenada especificada (`coord`).
    ///
    /// Retorna o resultado e, opcionalmente, o tipo de navio afundado.
    /// Retorna um erro se a célula já tiver sido atacada anteriormente.
    pub fn receive_attack(&mut self, coord: Coordinate) -> Result<AttackResult, DomainError> {
        if coord.col() >= self.size || coord.row() >= self.size {
            return Err(DomainError::InvalidCoordinate(coord.col(), coord.row()));
        }
        match self.cell(coord) {
            CellState::Missed | CellState::Hit => {
                Err(DomainError::CellAlreadyAttacked(coord.col(), coord.row()))
            }
            CellState::Empty => {
                self.set_cell(coord, CellState::Missed);
                Ok(AttackResult::Miss)
            }
            CellState::Ship => {
                self.set_cell(coord, CellState::Hit);
                // Procura o navio e registra o acerto.
                for ship in self.ships.iter_mut() {
                    if ship.occupies(&coord) {
                        ship.receive_hit(coord);
                        return if ship.is_sunk() {
                            Ok(AttackResult::Sunk(ship.kind()))
                        } else {
                            Ok(AttackResult::Hit)
                        };
                    }
                }
                // Nunca deve chegar aqui se o tabuleiro estiver internamente consistente.
                Ok(AttackResult::Hit)
            }
        }
    }

    // ── Consultas ─────────────────────────────────────────────────────────────

    /// Retorna `true` quando todos os navios tiverem sido afundados.
    pub fn all_ships_sunk(&self) -> bool {
        self.ships.iter().all(|s| s.is_sunk())
    }

    pub fn ships(&self) -> &[Ship] {
        &self.ships
    }

    /// Quantos navios ainda estão flutuando.
    pub fn ships_remaining(&self) -> usize {
        self.ships.iter().filter(|s| !s.is_sunk()).count()
    }

    /// Retorna todas as coordenadas onde há um navio presente (para validação de posicionamento, etc.).
    pub fn occupied_coordinates(&self) -> Vec<Coordinate> {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, &s)| s == CellState::Ship || s == CellState::Hit)
            .map(|(i, _)| {
                let col = (i % self.size as usize) as u8;
                let row = (i / self.size as usize) as u8;
                Coordinate::new_unchecked(col, row)
            })
            .collect()
    }

    /// Retorna todas as coordenadas que já foram atacadas (acerto ou água).
    pub fn attacked_coordinates(&self) -> Vec<Coordinate> {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, &s)| s == CellState::Missed || s == CellState::Hit)
            .map(|(i, _)| {
                let col = (i % self.size as usize) as u8;
                let row = (i / self.size as usize) as u8;
                Coordinate::new_unchecked(col, row)
            })
            .collect()
    }

    /// Retorna todas as coordenadas que ainda não foram atacadas.
    pub fn unattacked_coordinates(&self) -> Vec<Coordinate> {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, &s)| s == CellState::Empty || s == CellState::Ship)
            .map(|(i, _)| {
                let col = (i % self.size as usize) as u8;
                let row = (i / self.size as usize) as u8;
                Coordinate::new_unchecked(col, row)
            })
            .collect()
    }

    /// Tipos de navio que ainda estão vivos (não afundados).
    pub fn surviving_ship_kinds(&self) -> Vec<ShipKind> {
        self.ships
            .iter()
            .filter(|s| !s.is_sunk())
            .map(|s| s.kind())
            .collect()
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{coordinate::Coordinate, ship::{Ship, ShipKind}};

    fn destroyer_at(col: u8, row: u8) -> Ship {
        Ship::new(
            ShipKind::Destroyer,
            vec![
                Coordinate::new_unchecked(col, row),
                Coordinate::new_unchecked(col + 1, row),
            ],
        )
    }

    #[test]
    fn empty_board_has_no_ships() {
        let board = Board::new();
        assert_eq!(board.ships().len(), 0);
        assert!(board.all_ships_sunk()); // vacuamente verdadeiro
    }

    #[test]
    fn placing_ship_marks_cells() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(0, 0)).unwrap();
        assert_eq!(board.cell(Coordinate::new_unchecked(0, 0)), CellState::Ship);
        assert_eq!(board.cell(Coordinate::new_unchecked(1, 0)), CellState::Ship);
        assert_eq!(board.cell(Coordinate::new_unchecked(2, 0)), CellState::Empty);
    }

    #[test]
    fn overlapping_ships_return_error() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(0, 0)).unwrap();
        let result = board.place_ship(destroyer_at(0, 0));
        assert!(result.is_err());
    }

    #[test]
    fn attack_miss_returns_miss() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(5, 5)).unwrap();
        let result = board.receive_attack(Coordinate::new_unchecked(0, 0)).unwrap();
        assert_eq!(result, AttackResult::Miss);
    }

    #[test]
    fn attack_hit_returns_hit() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(0, 0)).unwrap();
        let result = board.receive_attack(Coordinate::new_unchecked(0, 0)).unwrap();
        assert_eq!(result, AttackResult::Hit);
    }

    #[test]
    fn sinking_all_ships_ends_game() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(0, 0)).unwrap();
        board.receive_attack(Coordinate::new_unchecked(0, 0)).unwrap();
        board.receive_attack(Coordinate::new_unchecked(1, 0)).unwrap();
        assert!(board.all_ships_sunk());
    }

    #[test]
    fn double_attack_returns_error() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(0, 0)).unwrap();
        board.receive_attack(Coordinate::new_unchecked(0, 0)).unwrap();
        let result = board.receive_attack(Coordinate::new_unchecked(0, 0));
        assert!(result.is_err());
    }

    #[test]
    fn ships_remaining_decrements_on_sink() {
        let mut board = Board::new();
        board.place_ship(destroyer_at(0, 0)).unwrap();
        assert_eq!(board.ships_remaining(), 1);
        board.receive_attack(Coordinate::new_unchecked(0, 0)).unwrap();
        board.receive_attack(Coordinate::new_unchecked(1, 0)).unwrap();
        assert_eq!(board.ships_remaining(), 0);
    }
}
