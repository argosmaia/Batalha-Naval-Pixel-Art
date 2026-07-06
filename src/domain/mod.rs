//! Módulo de Domínio – o anel mais interno da Arquitetura Limpa (Clean Architecture).
//!
//! # Regras
//! - NÃO importar de `renderer`, `audio`, `networking`, `persistence` ou `ui`.
//! - Todos os tipos são em Rust puro — sem `wgpu`, sem `winit`, sem `rodio`.
//! - A validação acontece aqui; outras camadas confiam nestes tipos.

pub mod attack;
pub mod board;
pub mod bombardment;
pub mod coordinate;
pub mod fleet;
pub mod game;
pub mod player;
pub mod radar;
pub mod ship;
pub mod turn;
