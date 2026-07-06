//! Utilitários para geração de números aleatórios.
//!
//! Envoltório simples (wrapper) sobre o crate `rand` para permitir sementes (seeding) para fins de reprodutibilidade em testes.

use rand::{rngs::StdRng, seq::SliceRandom, Rng as RandRng, SeedableRng};

/// Um gerador de números aleatórios inicializável com semente (seed).
pub struct Rng(StdRng);

impl Rng {
    /// Cria um novo gerador de números aleatórios usando uma semente aleatória (entropia fornecida pelo SO).
    pub fn new() -> Self {
        Self(StdRng::from_entropy())
    }

    /// Cria um gerador determinístico a partir de uma semente fixa (útil para testes).
    pub fn seeded(seed: u64) -> Self {
        Self(StdRng::seed_from_u64(seed))
    }

    /// Gera um `usize` aleatório no intervalo `[0, upper)`.
    pub fn usize_below(&mut self, upper: usize) -> usize {
        if upper == 0 { return 0; }
        self.0.gen_range(0..upper)
    }

    /// Gera um `f32` aleatório no intervalo `[0.0, 1.0)`.
    pub fn f32(&mut self) -> f32 {
        self.0.gen()
    }

    /// Embaralha uma fatia (slice) in-place de forma aleatória.
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        slice.shuffle(&mut self.0);
    }

    /// Escolhe um elemento aleatório de uma fatia (slice) não vazia.
    pub fn choose<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        slice.choose(&mut self.0)
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_rng_is_deterministic() {
        let mut a = Rng::seeded(42);
        let mut b = Rng::seeded(42);
        let va: Vec<usize> = (0..10).map(|_| a.usize_below(100)).collect();
        let vb: Vec<usize> = (0..10).map(|_| b.usize_below(100)).collect();
        assert_eq!(va, vb);
    }
}
