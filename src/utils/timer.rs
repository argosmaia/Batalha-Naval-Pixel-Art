//! Temporizador de passo fixo (Fixed timestep).
//!
//! Desacopla o FPS de renderização das atualizações da lógica do jogo.
//! O loop de jogo acumula o tempo real decorrido; cada vez que o acumulador
//! excede `step_ms`, um tick lógico é consumido.
//!
//! # Exemplo
//! ```ignore
//! let mut ts = FixedTimestep::new(16); // 16ms ≈ lógica a 60 Hz
//! loop {
//!     let now = std::time::Instant::now();
//!     ts.tick(now);
//!     while ts.should_update() {
//!         update_game();
//!     }
//!     render();
//! }
//! ```

use std::time::{Duration, Instant};

/// Acumulador de passo fixo.
pub struct FixedTimestep {
    step: Duration,
    accumulator: Duration,
    last_tick: Instant,
}

impl FixedTimestep {
    /// Cria um novo temporizador com o passo fornecido em milissegundos.
    pub fn new(step_ms: u64) -> Self {
        Self {
            step: Duration::from_millis(step_ms),
            accumulator: Duration::ZERO,
            last_tick: Instant::now(),
        }
    }

    /// Avança o acumulador com o tempo real decorrido desde a última chamada.
    pub fn tick(&mut self, now: Instant) {
        let elapsed = now.duration_since(self.last_tick);
        self.last_tick = now;
        // Limita em 250ms para evitar a espiral da morte (spiral-of-death) em frames lentos.
        self.accumulator += elapsed.min(Duration::from_millis(250));
    }

    /// Retorna `true` e consome um passo caso o acumulador possua tempo acumulado suficiente.
    pub fn should_update(&mut self) -> bool {
        if self.accumulator >= self.step {
            self.accumulator -= self.step;
            true
        } else {
            false
        }
    }

    /// A duração do passo fixo.
    pub fn step(&self) -> Duration {
        self.step
    }

    /// Fração do passo atual que foi acumulada [0.0, 1.0].
    /// Útil para interpolação de renderização.
    pub fn alpha(&self) -> f32 {
        self.accumulator.as_secs_f32() / self.step.as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_elapsed_does_not_update() {
        let mut ts = FixedTimestep::new(16);
        // Simula nenhum tempo decorrendo: não chama o tick
        assert!(!ts.should_update());
    }

    #[test]
    fn enough_elapsed_triggers_update() {
        let mut ts = FixedTimestep::new(16);
        // Força manualmente o acumulador
        ts.accumulator = Duration::from_millis(32);
        assert!(ts.should_update());
        assert!(ts.should_update()); // Dois passos cabem em 32ms
        assert!(!ts.should_update());
    }
}
