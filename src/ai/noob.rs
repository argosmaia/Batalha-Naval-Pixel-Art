//! IA Noob — puramente aleatória, sem memória.
//!
//! # Algoritmo
//! Escolhe uniformemente ao acaso a partir de células não atacadas.
//! Nenhum estado é mantido entre os turnos.
//!
//! # Complexidade
//! O(n) por turno, onde n = células não atacadas restantes.

use crate::{
    ai::traits::{AiStrategy, BoardSnapshot},
    domain::{attack::AttackResult, coordinate::Coordinate},
    utils::random::Rng,
};

pub struct NoobAi {
    rng: Rng,
}

impl NoobAi {
    pub fn new() -> Self {
        Self { rng: Rng::new() }
    }
}

impl AiStrategy for NoobAi {
    fn choose_attack(&mut self, snapshot: &BoardSnapshot) -> Coordinate {
        let unattacked = snapshot.unattacked_coords();
        debug_assert!(!unattacked.is_empty(), "NoobAi: nenhuma célula não atacada restante");
        let idx = self.rng.usize_below(unattacked.len());
        let coord = unattacked[idx];
        log::debug!("[IA::Noob] Escolheu {:?} (aleatório)", coord);
        coord
    }

    fn on_result(&mut self, _coord: Coordinate, _result: AttackResult) {
        // Sem memória — nada a fazer.
    }

    fn name(&self) -> &'static str { "Noob" }
}

impl Default for NoobAi {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;

    #[test]
    fn noob_always_picks_unattacked_cell() {
        let mut ai = NoobAi::new();
        let snapshot = BoardSnapshot::new(10, vec![ShipKind::Destroyer]);
        let coord = ai.choose_attack(&snapshot);
        assert!(snapshot.is_unattacked(coord));
    }
}
