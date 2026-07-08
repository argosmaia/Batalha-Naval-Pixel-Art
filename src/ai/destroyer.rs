//! IA Destroyer — Caça (Hunt) + Alvo (Target) + Mapa de Calor + Poda de Hipóteses.
//!
//! # Algoritmo
//! Um híbrido das estratégias Player e Killer:
//!
//! 1. **Modo Caça (Hunt)**: Usa o mapa de calor do Monte Carlo para escolher a melhor célula inexplorada.
//!    Diferente do Player, o Destroyer nunca escolhe ao acaso — ele sempre escolhe a célula
//!    estatisticamente melhor.
//!
//! 2. **Modo Alvo (Target)** (após um acerto): Gera vizinhos e os ordena pelos seus valores no
//!    mapa de probabilidade, atacando o mais provável primeiro.
//!    Poda vizinhos que forem inconsistentes com o alinhamento de acertos atual.
//!
//! 3. **Poda de Hipóteses**: Assim que dois acertos colineares forem confirmados, a IA
//!    restringe sua fila de alvos apenas para células ao longo daquele eixo.
//!
//! Esta combinação de BFS com ordenação probabilística e poda de eixo torna
//! a IA Destroyer significativamente mais eficiente que o nível Player.

use crate::{
    ai::{
        monte_carlo,
        probability_map::{ProbabilityMap, SIZE},
        traits::{AiStrategy, BoardSnapshot},
    },
    domain::{
        attack::AttackResult,
        coordinate::{Coordinate, BOARD_SIZE},
    },
};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq)]
enum Mode {
    Hunt,
    Target,
}

/// Hipótese de direção para o navio atualmente sendo mirado.
#[derive(Debug, Clone, PartialEq)]
enum Axis {
    Unknown,
    Horizontal,
    Vertical,
}

pub struct DestroyerAi {
    simulations: usize,
    mode: Mode,
    axis: Axis,
    active_hits: Vec<Coordinate>,
    target_queue: VecDeque<Coordinate>,
}

impl DestroyerAi {
    pub fn new(simulations: usize) -> Self {
        Self {
            simulations,
            mode: Mode::Hunt,
            axis: Axis::Unknown,
            active_hits: Vec::new(),
            target_queue: VecDeque::new(),
        }
    }

    fn heat_hunt(&self, snapshot: &BoardSnapshot) -> Coordinate {
        let heat = monte_carlo::run(snapshot, self.simulations);
        monte_carlo::best_target(&heat, snapshot).unwrap_or_else(|| snapshot.unattacked_coords()[0])
    }

    fn sorted_neighbours(&self, snapshot: &BoardSnapshot) -> Vec<Coordinate> {
        // Coleta todos os vizinhos não atacados dos acertos ativos, filtrados pelo eixo.
        let mut candidates: Vec<Coordinate> = Vec::new();
        for &hit in &self.active_hits {
            let (c, r) = (hit.col() as i32, hit.row() as i32);
            let deltas: &[(i32, i32)] = match self.axis {
                Axis::Horizontal => &[(-1, 0), (1, 0)],
                Axis::Vertical => &[(0, -1), (0, 1)],
                Axis::Unknown => &[(-1, 0), (1, 0), (0, -1), (0, 1)],
            };
            for &(dc, dr) in deltas {
                let nc = c + dc;
                let nr = r + dr;
                if nc >= 0 && nr >= 0 && nc < snapshot.size as i32 && nr < snapshot.size as i32 {
                    let coord = Coordinate::new_unchecked(nc as u8, nr as u8);
                    if snapshot.is_unattacked(coord) && !candidates.contains(&coord) {
                        candidates.push(coord);
                    }
                }
            }
        }

        // Ordena pelo mapa de probabilidade (melhor primeiro).
        let prob = ProbabilityMap::build(snapshot);
        candidates.sort_by(|a, b| {
            let va = prob.values[a.row() as usize][a.col() as usize];
            let vb = prob.values[b.row() as usize][b.col() as usize];
            vb.partial_cmp(&va).unwrap_or(std::cmp::Ordering::Equal)
        });
        candidates
    }

    fn infer_axis(&mut self) {
        if self.active_hits.len() < 2 {
            return;
        }
        let first = self.active_hits[0];
        let second = self.active_hits[1];
        if first.row() == second.row() {
            self.axis = Axis::Horizontal;
        } else if first.col() == second.col() {
            self.axis = Axis::Vertical;
        }
    }
}

impl AiStrategy for DestroyerAi {
    fn choose_attack(&mut self, snapshot: &BoardSnapshot) -> Coordinate {
        match self.mode {
            Mode::Hunt => {
                let c = self.heat_hunt(snapshot);
                log::debug!("[IA::Destroyer] Caça → {:?}", c);
                c
            }
            Mode::Target => {
                // Reconstrói a fila ordenada de vizinhos.
                let neighbours = self.sorted_neighbours(snapshot);
                // Desenfileira da fila pré-calculada primeiro.
                while let Some(c) = self.target_queue.pop_front() {
                    if snapshot.is_unattacked(c) {
                        log::debug!("[IA::Destroyer] Alvo (enfileirado) → {:?}", c);
                        return c;
                    }
                }
                // Usa os vizinhos recém-ordenados.
                for n in &neighbours {
                    if snapshot.is_unattacked(*n) {
                        log::debug!("[IA::Destroyer] Alvo (vizinho) → {:?}", n);
                        return *n;
                    }
                }
                // Alternativa de fallback.
                self.mode = Mode::Hunt;
                self.axis = Axis::Unknown;
                self.active_hits.clear();
                self.heat_hunt(snapshot)
            }
        }
    }

    fn on_result(&mut self, coord: Coordinate, result: AttackResult) {
        match result {
            AttackResult::Hit => {
                self.active_hits.push(coord);
                self.infer_axis();
                self.mode = Mode::Target;
                log::debug!("[IA::Destroyer] Acerto {:?}, eixo={:?}", coord, self.axis);
            }
            AttackResult::Sunk(_) => {
                self.mode = Mode::Hunt;
                self.axis = Axis::Unknown;
                self.active_hits.clear();
                self.target_queue.clear();
                log::debug!("[IA::Destroyer] Afundou — Modo Caça");
            }
            AttackResult::Miss => { /* permanece no modo atual */ }
        }
    }

    fn name(&self) -> &'static str {
        "Destroyer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;

    #[test]
    fn destroyer_picks_unattacked() {
        let mut ai = DestroyerAi::new(50);
        let snapshot = BoardSnapshot::new(10, vec![ShipKind::Carrier]);
        let coord = ai.choose_attack(&snapshot);
        assert!(snapshot.is_unattacked(coord));
    }

    #[test]
    fn axis_inferred_after_two_hits() {
        let mut ai = DestroyerAi::new(50);
        ai.on_result(Coordinate::new_unchecked(3, 3), AttackResult::Hit);
        ai.on_result(Coordinate::new_unchecked(4, 3), AttackResult::Hit);
        assert_eq!(ai.axis, Axis::Horizontal);
    }
}
