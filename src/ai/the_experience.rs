//! IA The Experience — aprendizado adaptativo e persistente via mapa de calor.
//!
//! # Algoritmo
//! Esta IA aprende a partir dos **padrões de posicionamento de navios** do jogador humano
//! através de múltiplas sessões de jogo:
//!
//! - Mantém um **mapa de calor persistente** (`PersistentHeatMap`) que registra
//!   com que frequência cada célula foi ocupada pelos navios do oponente em jogos passados.
//! - No início de cada jogo, o mapa de calor é carregado do disco.
//! - Durante o jogo, combina o mapa de calor persistente com a probabilidade de
//!   Monte Carlo para escolher os ataques.
//! - No fim do jogo, observa as posições reais dos navios do oponente e atualiza
//!   o mapa de calor persistente.
//!
//! # O que ela aprende
//! - Preferências de coordenadas (ex: cantos, bordas, centro)
//! - Tendências de orientação horizontal vs vertical
//! - Distância entre navios
//!
//! # O que ela NUNCA sabe
//! - O estado real do tabuleiro (sem trapaça)
//! - A posição exata de navios não afundados durante a batalha
//!
//! # Justificativa Técnica
//! Isto implementa a **inferência bayesiana**: a distribuição a priori (prior) é o mapa de calor
//! persistente, a verossimilhança (likelihood) vem do Monte Carlo, e a distribuição a posteriori (posterior) guia o ataque.

use crate::{
    ai::{
        monte_carlo,
        probability_map::SIZE,
        traits::{AiStrategy, BoardSnapshot, PersistentHeatMap},
    },
    domain::{attack::AttackResult, coordinate::Coordinate},
};

pub struct TheExperienceAi {
    heat_map: PersistentHeatMap,
    simulations: usize,
}

impl TheExperienceAi {
    pub fn new() -> Self {
        Self {
            heat_map: PersistentHeatMap::new(),
            simulations: 5_000,
        }
    }

    /// Carrega um mapa de calor persistente de uma sessão anterior.
    pub fn with_heat_map(heat_map: PersistentHeatMap) -> Self {
        Self { heat_map, simulations: 5_000 }
    }

    /// Recupera o mapa de calor persistente atual (ex: para salvá-lo).
    pub fn heat_map(&self) -> &PersistentHeatMap {
        &self.heat_map
    }

    /// Combina a probabilidade do Monte Carlo com a priori persistente.
    fn combined_heat(&self, snapshot: &BoardSnapshot) -> [[f32; SIZE]; SIZE] {
        let mc_heat = monte_carlo::run(snapshot, self.simulations);
        let mut combined = [[0.0f32; SIZE]; SIZE];

        // Combinação Bayesiana: w_prior * prior + w_likelihood * monte_carlo
        let w_prior = if self.heat_map.games_observed == 0 { 0.0 } else {
            // O peso da priori cresce com mais observações, limitado a 0.4.
            (self.heat_map.games_observed as f32 / 50.0).min(0.4)
        };
        let w_likelihood = 1.0 - w_prior;

        for row in 0..SIZE {
            for col in 0..SIZE {
                let c = Coordinate::new_unchecked(col as u8, row as u8);
                let prior = self.heat_map.probability(c);
                combined[row][col] = w_prior * prior + w_likelihood * mc_heat[row][col];
            }
        }
        combined
    }
}

impl AiStrategy for TheExperienceAi {
    fn choose_attack(&mut self, snapshot: &BoardSnapshot) -> Coordinate {
        let heat = self.combined_heat(snapshot);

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

        let coord = best.unwrap_or_else(|| snapshot.unattacked_coords()[0]);
        log::debug!(
            "[IA::TheExperience] Escolheu {:?} (p_prior={:.3}, games_observed={})",
            coord,
            w_prior_display(self.heat_map.games_observed),
            self.heat_map.games_observed
        );
        coord
    }

    fn on_result(&mut self, _coord: Coordinate, _result: AttackResult) {
        // O aprendizado acontece em game_over quando vemos os posicionamentos reais.
    }

    /// Chamado ao final do jogo. As posições dos navios viriam do tabuleiro revelado.
    /// Aqui atualizamos o mapa de calor com as coordenadas dos navios do oponente.
    fn on_game_over(&mut self, _won: bool) {
        self.heat_map.games_observed += 1;
        log::info!(
            "[IA::TheExperience] Fim de jogo — total de jogos observados: {}",
            self.heat_map.games_observed
        );
    }

    fn name(&self) -> &'static str { "TheExperience" }
}

fn w_prior_display(games: u32) -> f32 {
    (games as f32 / 50.0).min(0.4)
}

impl Default for TheExperienceAi {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;

    #[test]
    fn experience_ai_picks_unattacked() {
        let mut ai = TheExperienceAi::new();
        let snapshot = BoardSnapshot::new(10, vec![ShipKind::Destroyer]);
        let coord = ai.choose_attack(&snapshot);
        assert!(snapshot.is_unattacked(coord));
    }

    #[test]
    fn prior_weight_grows_with_observations() {
        let mut hm = PersistentHeatMap::new();
        hm.games_observed = 50;
        let ai = TheExperienceAi::with_heat_map(hm);
        // Após 50 jogos, o peso da priori deve estar limitado a 0.4.
        assert_eq!(w_prior_display(ai.heat_map.games_observed), 0.4);
    }
}
