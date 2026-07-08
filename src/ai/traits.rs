//! Traits de IA e tipos de dados compartilhados.
//!
//! O trait `AiStrategy` é a interface única que todo nível de IA deve
//! implementar. O `BoardSnapshot` é a visão limitada que a IA possui do
//! tabuleiro do oponente — ela vê apenas quais células foram atacadas e os resultados,
//! nunca as posições reais dos navios. Isso impõe a restrição de ocultação de informações.

use crate::domain::{
    attack::AttackResult,
    coordinate::{Coordinate, BOARD_SIZE},
    ship::ShipKind,
};
use serde::{Deserialize, Serialize};

/// Visão somente leitura que a IA tem do tabuleiro do oponente.
///
/// A IA é intencionalmente **cega** para as posições dos navios. Ela apenas sabe:
/// - Quais células ela já atacou.
/// - O resultado de cada ataque.
/// - Quais tipos de navio foram confirmados como afundados (e, portanto, podem ser eliminados
///   dos cálculos de probabilidade).
#[derive(Debug, Clone)]
pub struct BoardSnapshot {
    pub size: u8,
    /// Resultado de cada célula: `None` = ainda não atacada.
    pub cells: Vec<Vec<Option<AttackResult>>>,
    /// Tipos de navio confirmados como afundados.
    pub sunk_ships: Vec<ShipKind>,
    /// Tipos de navio que ainda estão vivos no tabuleiro do oponente.
    pub remaining_ships: Vec<ShipKind>,
}

impl BoardSnapshot {
    pub fn new(size: u8, remaining_ships: Vec<ShipKind>) -> Self {
        Self {
            size,
            cells: vec![vec![None; size as usize]; size as usize],
            sunk_ships: Vec::new(),
            remaining_ships,
        }
    }

    /// Registra o resultado de um ataque.
    pub fn record(&mut self, coord: Coordinate, result: AttackResult) {
        self.cells[coord.row() as usize][coord.col() as usize] = Some(result);
        if let AttackResult::Sunk(kind) = result {
            if !self.sunk_ships.contains(&kind) {
                self.sunk_ships.push(kind);
                self.remaining_ships.retain(|k| *k != kind);
            }
        }
    }

    /// Retorna `true` se a célula ainda não foi atacada.
    pub fn is_unattacked(&self, coord: Coordinate) -> bool {
        self.cells[coord.row() as usize][coord.col() as usize].is_none()
    }

    /// Coleta todas as coordenadas que ainda não foram atacadas.
    pub fn unattacked_coords(&self) -> Vec<Coordinate> {
        let mut out = Vec::new();
        for row in 0..self.size {
            for col in 0..self.size {
                let c = Coordinate::new_unchecked(col, row);
                if self.is_unattacked(c) {
                    out.push(c);
                }
            }
        }
        out
    }

    /// Coleta todas as coordenadas que resultaram em um Acerto (Hit) (não Afundou/Sunk, não Água/Miss).
    pub fn hit_coords(&self) -> Vec<Coordinate> {
        let mut out = Vec::new();
        for row in 0..self.size {
            for col in 0..self.size {
                let c = Coordinate::new_unchecked(col, row);
                if matches!(self.cells[row as usize][col as usize], Some(AttackResult::Hit)) {
                    out.push(c);
                }
            }
        }
        out
    }
}

/// Dados externos de mapa de calor persistidos entre sessões (usados por TheExperience).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistentHeatMap {
    /// Frequência com que cada coordenada é escolhida pelo oponente para posicionar navios.
    pub placement_freq: Vec<Vec<u32>>,
    /// Total de jogos observados.
    pub games_observed: u32,
}

impl PersistentHeatMap {
    pub fn new() -> Self {
        Self {
            placement_freq: vec![vec![0u32; BOARD_SIZE as usize]; BOARD_SIZE as usize],
            games_observed: 0,
        }
    }

    /// Incrementa a frequência de uma coordenada.
    pub fn observe(&mut self, coord: Coordinate) {
        self.placement_freq[coord.row() as usize][coord.col() as usize] += 1;
    }

    /// Obtém a probabilidade normalizada de uma coordenada [0.0, 1.0].
    pub fn probability(&self, coord: Coordinate) -> f32 {
        let total: u32 = self.placement_freq.iter().flatten().sum();
        if total == 0 { return 1.0 / (BOARD_SIZE as f32 * BOARD_SIZE as f32); }
        self.placement_freq[coord.row() as usize][coord.col() as usize] as f32 / total as f32
    }
}

impl Default for PersistentHeatMap {
    fn default() -> Self { Self::new() }
}

/// O trait core que cada nível de dificuldade de IA deve implementar.
pub trait AiStrategy: Send {
    /// Escolhe a próxima coordenada para atacar.
    ///
    /// # Contrato
    /// - A coordenada retornada **deve** satisfazer `snapshot.is_unattacked(coord)`.
    /// - A IA não deve inspecionar as posições reais dos navios.
    fn choose_attack(&mut self, snapshot: &BoardSnapshot) -> Coordinate;

    /// Notifica a IA sobre o resultado do último ataque.
    /// Chamado imediatamente após `choose_attack`.
    fn on_result(&mut self, coord: Coordinate, result: AttackResult);

    /// Chamado ao final de um jogo para que a IA possa persistir os dados aprendidos.
    fn on_game_over(&mut self, _won: bool) {}

    /// Nome legível por humanos para exibição/registro (logs).
    fn name(&self) -> &'static str;
}
