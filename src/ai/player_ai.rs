//! IA de nível Jogador (Player) — modo Caça (Hunt) + Alvo (Target).
//!
//! # Algoritmo
//! Dois modos:
//! 1. **Modo Caça (Hunt)**: seleção aleatória de células (padrão de tabuleiro de xadrez para eficiência).
//! 2. **Modo Alvo (Target)**: após um acerto, o algoritmo BFS explora os 4 vizinhos cardinais
//!    das células de acerto conhecidas até o navio ser afundado (AttackResult::Sunk).
//!
//! # Justificativa técnica
//! O BFS é usado (em vez de DFS) porque ele explora primeiro as células mais próximas do
//! acerto conhecido, o que naturalmente segue o formato de um navio.

use std::collections::VecDeque;
use crate::{
    ai::traits::{AiStrategy, BoardSnapshot},
    domain::{attack::AttackResult, coordinate::{Coordinate, BOARD_SIZE}},
    utils::random::Rng,
};

/// Os dois modos operacionais desta IA.
#[derive(Debug, Clone, PartialEq)]
enum Mode {
    Hunt,
    Target,
}

pub struct PlayerAi {
    rng: Rng,
    mode: Mode,
    /// Fila de células candidatas para atacar no modo Alvo (fronteira BFS).
    target_queue: VecDeque<Coordinate>,
    /// As células de acerto pertencentes ao navio atualmente sob mira.
    active_hits: Vec<Coordinate>,
    board_size: u8,
}

impl PlayerAi {
    pub fn new(board_size: u8) -> Self {
        Self {
            rng: Rng::new(),
            mode: Mode::Hunt,
            target_queue: VecDeque::new(),
            active_hits: Vec::new(),
            board_size,
        }
    }

    /// Gera os vizinhos de `coord` que estão dentro dos limites e não foram atacados.
    fn neighbours(&self, coord: Coordinate, snapshot: &BoardSnapshot) -> Vec<Coordinate> {
        let (col, row) = (coord.col() as i32, coord.row() as i32);
        [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)]
            .iter()
            .filter_map(|(dc, dr)| {
                let nc = col + dc;
                let nr = row + dr;
                if nc >= 0 && nr >= 0 && nc < self.board_size as i32 && nr < self.board_size as i32 {
                    let c = Coordinate::new_unchecked(nc as u8, nr as u8);
                    if snapshot.is_unattacked(c) { Some(c) } else { None }
                } else {
                    None
                }
            })
            .collect()
    }

    /// Adiciona todos os vizinhos válidos de `coord` na fila de alvos.
    fn enqueue_neighbours(&mut self, coord: Coordinate, snapshot: &BoardSnapshot) {
        for n in self.neighbours(coord, snapshot) {
            if !self.target_queue.contains(&n) {
                self.target_queue.push_back(n);
            }
        }
    }

    fn hunt(&mut self, snapshot: &BoardSnapshot) -> Coordinate {
        // Tabuleiro de xadrez: ataca apenas células onde (coluna + linha) é par.
        // Isso garante atingir qualquer navio de tamanho ≥ 2 enquanto ignora metade do tabuleiro.
        let checkerboard: Vec<Coordinate> = snapshot
            .unattacked_coords()
            .into_iter()
            .filter(|c| (c.col() + c.row()) % 2 == 0)
            .collect();

        let candidates = if !checkerboard.is_empty() {
            checkerboard
        } else {
            snapshot.unattacked_coords()
        };

        let idx = self.rng.usize_below(candidates.len());
        candidates[idx]
    }
}

impl AiStrategy for PlayerAi {
    fn choose_attack(&mut self, snapshot: &BoardSnapshot) -> Coordinate {
        match self.mode {
            Mode::Hunt => {
                let coord = self.hunt(snapshot);
                log::debug!("[IA::Player] Modo Caça → {:?}", coord);
                coord
            }
            Mode::Target => {
                // Desenfileira até encontrar uma célula não atacada.
                while let Some(c) = self.target_queue.pop_front() {
                    if snapshot.is_unattacked(c) {
                        log::debug!("[IA::Player] Modo Alvo → {:?}", c);
                        return c;
                    }
                }
                // Fila esgotada — volta para o modo Caça.
                self.mode = Mode::Hunt;
                self.active_hits.clear();
                self.hunt(snapshot)
            }
        }
    }

    fn on_result(&mut self, coord: Coordinate, result: AttackResult) {
        match result {
            AttackResult::Hit => {
                // Alterna para o modo Alvo e enfileira os vizinhos.
                self.active_hits.push(coord);
                // Enfileiraremos na próxima chamada choose_attack com o snapshot atualizado.
                // Guarda coord para posterior expansão de vizinhos.
                self.mode = Mode::Target;
                // Não conseguimos calcular vizinhos aqui (sem snapshot), por isso guardamos o acerto
                // e cuidamos disso em choose_attack por meio da fronteira.
                // Para simplificar: pré-adiciona os 4 vizinhos baseado em coordenadas brutas.
                let (c, r) = (coord.col() as i32, coord.row() as i32);
                for (dc, dr) in [(0i32,-1),(0,1),(-1,0),(1,0)] {
                    let nc = c + dc;
                    let nr = r + dr;
                    if nc >= 0 && nr >= 0 && nc < self.board_size as i32 && nr < self.board_size as i32 {
                        let candidate = Coordinate::new_unchecked(nc as u8, nr as u8);
                        if !self.target_queue.contains(&candidate) {
                            self.target_queue.push_back(candidate);
                        }
                    }
                }
                log::debug!("[IA::Player] Acerto em {:?} — alternando para modo Alvo", coord);
            }
            AttackResult::Sunk(_) => {
                // Navio afundado — limpa o estado de alvo e volta a caçar.
                self.mode = Mode::Hunt;
                self.target_queue.clear();
                self.active_hits.clear();
                log::debug!("[IA::Player] Navio afundou — retornando para modo Caça");
            }
            AttackResult::Miss => {
                // Permanece no modo atual.
            }
        }
    }

    fn name(&self) -> &'static str { "Player" }
}

impl Default for PlayerAi {
    fn default() -> Self { Self::new(10) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;

    #[test]
    fn starts_in_hunt_mode() {
        let ai = PlayerAi::new(10);
        assert_eq!(ai.mode, Mode::Hunt);
    }

    #[test]
    fn hit_switches_to_target_mode() {
        let mut ai = PlayerAi::new(10);
        let coord = Coordinate::new_unchecked(5, 5);
        ai.on_result(coord, AttackResult::Hit);
        assert_eq!(ai.mode, Mode::Target);
        assert!(!ai.target_queue.is_empty());
    }

    #[test]
    fn sunk_returns_to_hunt_mode() {
        let mut ai = PlayerAi::new(10);
        ai.on_result(Coordinate::new_unchecked(5, 5), AttackResult::Hit);
        ai.on_result(Coordinate::new_unchecked(5, 5), AttackResult::Sunk(ShipKind::Destroyer));
        assert_eq!(ai.mode, Mode::Hunt);
    }
}
