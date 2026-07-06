//! Camada de Aplicação — casos de uso e orquestração de serviços.
//!
//! Esta camada fica entre o mundo externo (UI, entrada, rede) e o
//! domínio. Ela coordena entidades de domínio, emite eventos e delega
//! a persistência/renderização por meio de traits de portas (ports).
//!
//! # Regras
//! - Esta camada pode usar `domain` e `core` livremente.
//! - Ela NÃO deve importar `renderer`, `audio`, `ui`, ou qualquer biblioteca gráfica.
//! - Ela se comunica com as camadas externas exclusivamente por meio de portas (ports).

pub mod ports;
pub mod start_game;
pub mod place_ship;
pub mod attack;
pub mod game_service;

pub use game_service::GameService;
