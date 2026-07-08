//! Mapa de probabilidade para direcionamento de mira da IA.
//!
//! # Algoritmo
//! Para cada célula não atacada, contamos quantos posicionamentos válidos de navios
//! dos navios restantes poderiam cobrir essa célula — esta é a abordagem de
//! **contagem de restrições** (constraint-counting), que é uma forma de busca do
//! **Problema de Satisfação de Restrições (CSP)**.
//!
//! # Complexidade
//! O(R * S * N) onde:
//! - R = tipos de navio restantes
//! - S = BOARD_SIZE²
//! - N = tamanho máximo do navio
//!
//! Recalculado após cada ataque.

use crate::{
    ai::traits::BoardSnapshot,
    domain::{
        attack::AttackResult,
        coordinate::{Coordinate, BOARD_SIZE},
        ship::ShipKind,
    },
};

pub const SIZE: usize = 20;

/// Uma matriz 20×20 (ou menor conforme o tamanho real do jogo) de probabilidades de ataque.
#[derive(Debug, Clone)]
pub struct ProbabilityMap {
    pub values: [[f32; SIZE]; SIZE],
}

impl ProbabilityMap {
    pub fn zeros() -> Self {
        Self { values: [[0.0; SIZE]; SIZE] }
    }

    /// Constrói o mapa de probabilidade a partir de um snapshot do tabuleiro.
    pub fn build(snapshot: &BoardSnapshot) -> Self {
        let mut counts = [[0u32; SIZE]; SIZE];
        let total_placements = Self::count_all_placements(snapshot, &mut counts);

        let mut map = Self::zeros();
        if total_placements == 0 {
            return map;
        }

        let size = snapshot.size as usize;
        // Normalização: células com água (Miss) conhecida recebem 0; acertos podem ser priorizados.
        for row in 0..size {
            for col in 0..size {
                let coord = Coordinate::new_unchecked(col as u8, row as u8);
                match snapshot.cells[row][col] {
                    Some(AttackResult::Miss) => map.values[row][col] = 0.0,
                    Some(AttackResult::Hit)  => map.values[row][col] = 0.0, // já atacada
                    Some(AttackResult::Sunk(_)) => map.values[row][col] = 0.0,
                    None => {
                        map.values[row][col] =
                            counts[row][col] as f32 / total_placements as f32;
                    }
                }
                let _ = coord;
            }
        }
        map
    }

    /// Itera todos os posicionamentos válidos horizontais e verticais de todos os navios
    /// restantes, acumulando as contagens.
    fn count_all_placements(
        snapshot: &BoardSnapshot,
        counts: &mut [[u32; SIZE]; SIZE],
    ) -> u64 {
        let mut total: u64 = 0;
        let size = snapshot.size as usize;
        for &kind in &snapshot.remaining_ships {
            let ship_size = kind.size() as usize;
            if ship_size > size { continue; }
            // Posicionamentos horizontais
            for row in 0..size {
                for col in 0..=size.saturating_sub(ship_size) {
                    if Self::placement_valid(snapshot, col, row, ship_size, true) {
                        for k in 0..ship_size {
                            counts[row][col + k] += 1;
                        }
                        total += 1;
                    }
                }
            }
            // Posicionamentos verticais
            for row in 0..=size.saturating_sub(ship_size) {
                for col in 0..size {
                    if Self::placement_valid(snapshot, col, row, ship_size, false) {
                        for k in 0..ship_size {
                            counts[row + k][col] += 1;
                        }
                        total += 1;
                    }
                }
            }
        }
        total
    }

    /// Um posicionamento é válido se nenhuma de suas células foi atacada com água (Miss),
    /// e pelo menos uma de suas células não foi atacada (caso contrário, não ajuda).
    fn placement_valid(
        snapshot: &BoardSnapshot,
        col: usize,
        row: usize,
        size: usize,
        horizontal: bool,
    ) -> bool {
        let mut has_unattacked = false;
        for k in 0..size {
            let (c, r) = if horizontal { (col + k, row) } else { (col, row + k) };
            if r >= snapshot.size as usize || c >= snapshot.size as usize {
                return false;
            }
            match snapshot.cells[r][c] {
                Some(AttackResult::Miss) => return false,  // bloqueado
                Some(AttackResult::Sunk(_)) => return false, // célula pertence a navio já afundado
                None => has_unattacked = true,
                Some(AttackResult::Hit) => { /* compatível */ }
            }
        }
        has_unattacked
    }

    /// Retorna a coordenada com maior probabilidade que ainda não foi atacada.
    pub fn best_target(&self, snapshot: &BoardSnapshot) -> Option<Coordinate> {
        let mut best_coord = None;
        let mut best_val = -1.0f32;
        let size = snapshot.size as usize;
        for row in 0..size {
            for col in 0..size {
                let c = Coordinate::new_unchecked(col as u8, row as u8);
                if snapshot.is_unattacked(c) && self.values[row][col] > best_val {
                    best_val = self.values[row][col];
                    best_coord = Some(c);
                }
            }
        }
        best_coord
    }

    /// Exibição legível do mapa (para logging de debug).
    pub fn display(&self) -> String {
        let mut s = String::new();
        for row in &self.values {
            let line: Vec<String> = row.iter().map(|v| format!("{:.2}", v)).collect();
            s.push_str(&line.join(" "));
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;

    #[test]
    fn empty_snapshot_generates_nonzero_probabilities() {
        let snapshot = BoardSnapshot::new(10, vec![ShipKind::Destroyer]);
        let map = ProbabilityMap::build(&snapshot);
        let total: f32 = map.values.iter().flatten().sum();
        assert!(total > 0.0);
    }

    #[test]
    fn missed_cells_have_zero_probability() {
        let mut snapshot = BoardSnapshot::new(10, vec![ShipKind::Destroyer]);
        let coord = Coordinate::new_unchecked(0, 0);
        snapshot.record(coord, AttackResult::Miss);
        let map = ProbabilityMap::build(&snapshot);
        assert_eq!(map.values[0][0], 0.0);
    }

    #[test]
    fn best_target_is_always_unattacked() {
        let mut snapshot = BoardSnapshot::new(10, vec![ShipKind::Carrier]);
        // Ataca um monte de células
        for col in 0..5u8 {
            snapshot.record(Coordinate::new_unchecked(col, 0), AttackResult::Miss);
        }
        let map = ProbabilityMap::build(&snapshot);
        if let Some(coord) = map.best_target(&snapshot) {
            assert!(snapshot.is_unattacked(coord));
        }
    }
}
