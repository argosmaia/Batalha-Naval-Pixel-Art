//! Entidade de domínio Navio (Ship).
//!
//! Um `Ship` é definido pelo seu tipo (que determina o seu tamanho),
//! sua posição no tabuleiro (conjunto de coordenadas `Coordinate` ocupadas) e
//! seu status atual (quantas células foram atingidas).

use crate::domain::coordinate::Coordinate;
use serde::{Deserialize, Serialize};

/// O tipo (e portanto o tamanho) de um navio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShipKind {
    /// Porta-Aviões — 5 células.
    Carrier,
    /// Encouraçado — 4 células.
    Battleship,
    /// Cruzador — 3 células.
    Cruiser,
    /// Submarino — 3 células.
    Submarine,
    /// Contratorpedeiro — 2 células.
    Destroyer,
}

impl ShipKind {
    /// Retorna o número de células que este navio ocupa.
    pub fn size(&self) -> u8 {
        match self {
            ShipKind::Carrier     => 5,
            ShipKind::Battleship  => 4,
            ShipKind::Cruiser     => 3,
            ShipKind::Submarine   => 3,
            ShipKind::Destroyer   => 2,
        }
    }

    /// Nome legível para humanos.
    pub fn name(&self) -> &'static str {
        match self {
            ShipKind::Carrier     => "Porta-Aviões",
            ShipKind::Battleship  => "Encouraçado",
            ShipKind::Cruiser     => "Cruzador",
            ShipKind::Submarine   => "Submarino",
            ShipKind::Destroyer   => "Contratorpedeiro",
        }
    }

    /// Todos os tipos de navio no Batalha Naval clássico (um de cada).
    pub fn all() -> [ShipKind; 5] {
        [
            ShipKind::Carrier,
            ShipKind::Battleship,
            ShipKind::Cruiser,
            ShipKind::Submarine,
            ShipKind::Destroyer,
        ]
    }
}

/// Direção do posicionamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Horizontal,
    Vertical,
}

/// Ciclo de vida atual de um navio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShipStatus {
    /// Nenhuma célula foi atingida.
    Intact,
    /// Pelo menos uma célula foi atingida, mas o navio ainda não afundou.
    Damaged,
    /// Todas as células foram atingidas.
    Sunk,
}

/// Um navio posicionado no tabuleiro.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ship {
    kind: ShipKind,
    /// As células exatas que este navio ocupa (na ordem de posicionamento).
    positions: Vec<Coordinate>,
    /// Quais posições foram atingidas.
    hit_positions: Vec<Coordinate>,
}

impl Ship {
    /// Cria um novo navio intacto nas posições dadas.
    ///
    /// # Panics
    /// Pânico (apenas em modo debug) se o número de posições não bater com o tamanho do tipo do navio.
    pub fn new(kind: ShipKind, positions: Vec<Coordinate>) -> Self {
        debug_assert_eq!(positions.len(), kind.size() as usize);
        Self {
            kind,
            positions,
            hit_positions: Vec::new(),
        }
    }

    pub fn kind(&self) -> ShipKind { self.kind }
    pub fn positions(&self) -> &[Coordinate] { &self.positions }
    pub fn hit_positions(&self) -> &[Coordinate] { &self.hit_positions }

    /// Registra um acerto na coordenada fornecida.
    /// Retorna `true` se a coordenada pertencer a este navio e ainda não tiver sido atingida.
    pub fn receive_hit(&mut self, coord: Coordinate) -> bool {
        if self.positions.contains(&coord) && !self.hit_positions.contains(&coord) {
            self.hit_positions.push(coord);
            true
        } else {
            false
        }
    }

    /// Verifica se este navio ocupa a coordenada fornecida.
    pub fn occupies(&self, coord: &Coordinate) -> bool {
        self.positions.contains(coord)
    }

    /// Estado de integridade atual.
    pub fn status(&self) -> ShipStatus {
        if self.hit_positions.is_empty() {
            ShipStatus::Intact
        } else if self.hit_positions.len() == self.positions.len() {
            ShipStatus::Sunk
        } else {
            ShipStatus::Damaged
        }
    }

    pub fn is_sunk(&self) -> bool {
        self.status() == ShipStatus::Sunk
    }

    /// Número de células restantes (não atingidas).
    pub fn remaining_cells(&self) -> usize {
        self.positions.len() - self.hit_positions.len()
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_destroyer() -> Ship {
        let positions = vec![
            Coordinate::new_unchecked(0, 0),
            Coordinate::new_unchecked(1, 0),
        ];
        Ship::new(ShipKind::Destroyer, positions)
    }

    #[test]
    fn new_ship_is_intact() {
        let ship = make_destroyer();
        assert_eq!(ship.status(), ShipStatus::Intact);
        assert!(!ship.is_sunk());
    }

    #[test]
    fn hit_ship_is_damaged() {
        let mut ship = make_destroyer();
        let hit = ship.receive_hit(Coordinate::new_unchecked(0, 0));
        assert!(hit);
        assert_eq!(ship.status(), ShipStatus::Damaged);
    }

    #[test]
    fn sinking_ship_changes_status() {
        let mut ship = make_destroyer();
        ship.receive_hit(Coordinate::new_unchecked(0, 0));
        ship.receive_hit(Coordinate::new_unchecked(1, 0));
        assert_eq!(ship.status(), ShipStatus::Sunk);
        assert!(ship.is_sunk());
    }

    #[test]
    fn duplicate_hit_is_ignored() {
        let mut ship = make_destroyer();
        assert!(ship.receive_hit(Coordinate::new_unchecked(0, 0)));
        assert!(!ship.receive_hit(Coordinate::new_unchecked(0, 0)));
        assert_eq!(ship.hit_positions().len(), 1);
    }

    #[test]
    fn ship_kind_sizes_are_correct() {
        assert_eq!(ShipKind::Carrier.size(), 5);
        assert_eq!(ShipKind::Battleship.size(), 4);
        assert_eq!(ShipKind::Cruiser.size(), 3);
        assert_eq!(ShipKind::Submarine.size(), 3);
        assert_eq!(ShipKind::Destroyer.size(), 2);
    }

    #[test]
    fn remaining_cells_decrements_on_hit() {
        let mut ship = make_destroyer();
        assert_eq!(ship.remaining_cells(), 2);
        ship.receive_hit(Coordinate::new_unchecked(0, 0));
        assert_eq!(ship.remaining_cells(), 1);
    }
}
