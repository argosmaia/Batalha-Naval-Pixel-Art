//! Simulação de Monte Carlo para direcionamento de mira da IA.
//!
//! # Algoritmo
//! 1. Roda `n` simulações. Cada simulação:
//!    a. Posiciona aleatoriamente todos os navios restantes em um tabuleiro.
//!    b. Aceita o posicionamento apenas se for **consistente** com os resultados
//!       de ataque conhecidos (acertos devem cair sobre navios, erros não).
//!    c. Incrementa um contador para cada célula que contiver um navio.
//! 2. Divide os contadores pelas simulações aceitas → mapa de calor de probabilidade.
//!
//! # Justificativa Técnica
//! - O Minimax não é aplicável porque Batalha Naval é um jogo de **informação oculta**.
//! - O Monte Carlo aproxima a distribuição de posicionamentos de navios compatíveis
//!   com as observações conhecidas — uma forma de **inferência bayesiana via amostragem**.
//! - 5000 simulações fornecem erro inferior a 1% em relação à contagem exaustiva em um tabuleiro 10×10
//!   na prática, rodando em menos de 10ms em hardwares modernos.

use crate::{
    ai::{probability_map::SIZE, traits::BoardSnapshot},
    domain::{
        attack::AttackResult,
        coordinate::{Coordinate, BOARD_SIZE},
        ship::ShipKind,
    },
    utils::random::Rng,
};

/// Roda a simulação de Monte Carlo e retorna um mapa de calor das contagens de ocupação de navios.
///
/// `simulations` — número de tabuleiros aleatórios a serem gerados.
/// Retorna uma matriz `[[f32; SIZE]; SIZE]` normalizada.
pub fn run(snapshot: &BoardSnapshot, simulations: usize) -> [[f32; SIZE]; SIZE] {
    let mut counts = [[0u32; SIZE]; SIZE];
    let mut accepted = 0u32;
    let mut rng = Rng::new();
    let size = snapshot.size as usize;

    for _ in 0..simulations {
        if let Some(board) = random_consistent_board(snapshot, &mut rng) {
            accepted += 1;
            for row in 0..size {
                for col in 0..size {
                    if board[row][col] {
                        counts[row][col] += 1;
                    }
                }
            }
        }
    }

    log::debug!("[IA::MonteCarlo] aceitou {}/{} simulações", accepted, simulations);

    if accepted == 0 {
        return [[1.0 / (size * size) as f32; SIZE]; SIZE];
    }

    let mut heat = [[0.0f32; SIZE]; SIZE];
    for row in 0..size {
        for col in 0..size {
            let c = Coordinate::new_unchecked(col as u8, row as u8);
            // Células já atacadas ficam como 0 na saída.
            if snapshot.is_unattacked(c) {
                heat[row][col] = counts[row][col] as f32 / accepted as f32;
            }
        }
    }
    heat
}

/// Gera um posicionamento aleatório de tabuleiro de `remaining_ships` que seja consistente
/// com os resultados de ataque conhecidos em `snapshot`.
fn random_consistent_board(
    snapshot: &BoardSnapshot,
    rng: &mut Rng,
) -> Option<[[bool; SIZE]; SIZE]> {
    let mut board = [[false; SIZE]; SIZE];
    let mut ships = snapshot.remaining_ships.clone();
    rng.shuffle(&mut ships);
    let size = snapshot.size as usize;

    for kind in ships {
        if !place_random_ship(&mut board, kind, rng, size) {
            return None;
        }
    }

    // Checagem de consistência: cada célula com Acerto (Hit) deve estar coberta por um navio.
    for row in 0..size {
        for col in 0..size {
            if matches!(snapshot.cells[row][col], Some(AttackResult::Hit)) {
                if !board[row][col] {
                    return None;
                }
            }
            // Cada célula de Água (Miss) NÃO deve estar coberta.
            if matches!(snapshot.cells[row][col], Some(AttackResult::Miss)) {
                if board[row][col] {
                    return None;
                }
            }
        }
    }

    Some(board)
}

/// Tenta posicionar um navio de tipo `kind` aleatoriamente no tabuleiro (`board`). Retorna `false` se nenhuma
/// posição válida for encontrada após várias tentativas.
fn place_random_ship(board: &mut [[bool; SIZE]; SIZE], kind: ShipKind, rng: &mut Rng, size_limit: usize) -> bool {
    let size = kind.size() as usize;
    const MAX_ATTEMPTS: usize = 200;

    for _ in 0..MAX_ATTEMPTS {
        let horizontal = rng.f32() < 0.5;
        let (max_col, max_row) = if horizontal {
            (size_limit.saturating_sub(size), size_limit.saturating_sub(1))
        } else {
            (size_limit.saturating_sub(1), size_limit.saturating_sub(size))
        };

        let col = rng.usize_below(max_col + 1);
        let row = rng.usize_below(max_row + 1);

        // Verifica se todas as células necessárias estão livres.
        let cells: Vec<(usize, usize)> = (0..size)
            .map(|k| if horizontal { (row, col + k) } else { (row + k, col) })
            .collect();

        if cells.iter().all(|&(r, c)| r < SIZE && c < SIZE && !board[r][c]) {
            for (r, c) in cells {
                board[r][c] = true;
            }
            return true;
        }
    }
    false
}

/// Retorna a coordenada com o maior valor de calor no Monte Carlo.
pub fn best_target(heat: &[[f32; SIZE]; SIZE], snapshot: &BoardSnapshot) -> Option<Coordinate> {
    let mut best = None;
    let mut best_val = -1.0f32;
    let size = snapshot.size as usize;
    for row in 0..size {
        for col in 0..size {
            let c = Coordinate::new_unchecked(col as u8, row as u8);
            if snapshot.is_unattacked(c) && heat[row][col] > best_val {
                best_val = heat[row][col];
                best = Some(c);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;
    use std::time::Instant;

    #[test]
    fn monte_carlo_runs_without_panic() {
        let snapshot = BoardSnapshot::new(10, vec![ShipKind::Destroyer, ShipKind::Cruiser]);
        let heat = run(&snapshot, 100);
        let total: f32 = heat.iter().flatten().sum();
        assert!(total > 0.0);
    }

    #[test]
    fn monte_carlo_5000_sims_under_500ms() {
        let snapshot = BoardSnapshot::new(10, vec![
            ShipKind::Carrier,
            ShipKind::Battleship,
            ShipKind::Cruiser,
            ShipKind::Submarine,
            ShipKind::Destroyer,
        ]);
        let start = Instant::now();
        let _ = run(&snapshot, 5_000);
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 500,
            "Monte Carlo muito lento: {}ms",
            elapsed.as_millis()
        );
    }
}
