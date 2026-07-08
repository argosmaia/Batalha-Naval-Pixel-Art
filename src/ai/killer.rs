//! IA Killer — mapa de probabilidade com Monte Carlo.
//!
//! # Algoritmo
//! A cada turno:
//! 1. Roda a simulação de Monte Carlo (5000 tabuleiros) para construir um mapa de calor.
//! 2. Ataca a célula com maior probabilidade.
//! 3. Após um acerto (Hit), continua usando o mapa de probabilidade para guiar os ataques a vizinhos.
//!
//! # Justificativa Técnica
//! O mapa de probabilidade via Monte Carlo fornece uma estimativa quase ideal de
//! onde os navios têm mais chances de estar, superando muito a estratégia de Hunt/Target
//! do nível Player. A abordagem de contagem de restrições é uma alternativa leve que
//! roda mais rápido quando o tabuleiro está esparso.

use crate::{
    ai::{
        monte_carlo,
        probability_map::ProbabilityMap,
        traits::{AiStrategy, BoardSnapshot},
    },
    domain::{attack::AttackResult, coordinate::Coordinate},
};

pub struct KillerAi {
    simulations: usize,
}

impl KillerAi {
    pub fn new(simulations: usize) -> Self {
        Self { simulations }
    }

    fn choose_with_probability(&self, snapshot: &BoardSnapshot) -> Coordinate {
        // Usa a contagem de restrições (rápido) se restar apenas 1 navio, caso contrário vai de Monte Carlo.
        if snapshot.remaining_ships.len() <= 1 {
            let prob_map = ProbabilityMap::build(snapshot);
            if let Some(c) = prob_map.best_target(snapshot) {
                return c;
            }
        }

        let heat = monte_carlo::run(snapshot, self.simulations);
        if let Some(c) = monte_carlo::best_target(&heat, snapshot) {
            log::debug!("[IA::Killer] Monte Carlo → {:?}", c);
            return c;
        }

        // Alternativa em caso de falha: contagem de restrições
        let prob_map = ProbabilityMap::build(snapshot);
        prob_map.best_target(snapshot)
            .unwrap_or_else(|| snapshot.unattacked_coords()[0])
    }
}

impl AiStrategy for KillerAi {
    fn choose_attack(&mut self, snapshot: &BoardSnapshot) -> Coordinate {
        self.choose_with_probability(snapshot)
    }

    fn on_result(&mut self, _coord: Coordinate, _result: AttackResult) {
        // O mapa de calor é reconstruído do zero a cada turno a partir do snapshot completo,
        // portanto nenhum estado incremental é necessário aqui.
    }

    fn name(&self) -> &'static str { "Killer" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ship::ShipKind;

    #[test]
    fn killer_always_picks_unattacked() {
        let mut ai = KillerAi::new(50); // poucas simulações para acelerar os testes
        let snapshot = BoardSnapshot::new(10, vec![ShipKind::Destroyer]);
        let coord = ai.choose_attack(&snapshot);
        assert!(snapshot.is_unattacked(coord));
    }
}
