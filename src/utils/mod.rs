//! Utilidades — auxiliares compartilhados sem lógica de negócio.

pub mod random;
pub mod timer;

pub use random::Rng;
pub use timer::FixedTimestep;
