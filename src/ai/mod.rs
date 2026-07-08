//! Módulo de IA — inteligência artificial clássica e determinística.
//!
//! # Arquitetura
//! - A IA se comunica **apenas** com a camada de domínio.
//! - Ela nunca interage com sprites, janelas, teclado ou mouse.
//! - Cada nível de dificuldade é uma struct de estratégia separada.
//!
//! # Níveis de Dificuldade
//! | Nível | Estratégia |
//! |---|---|
//! | `Noob` | Puramente aleatório, sem memória |
//! | `Player` | Caça + Alvo (Hunt + Target / BFS após um acerto) |
//! | `Killer` | Mapa de probabilidade (contagem de restrições) |
//! | `Destroyer` | Caça + Alvo + Mapa de Calor + poda de hipóteses |
//! | `TheExperience` | Adaptativo: mapas de calor persistidos, aprende com padrões do usuário |

pub mod traits;
pub mod noob;
pub mod player_ai;
pub mod probability_map;
pub mod monte_carlo;
pub mod killer;
pub mod destroyer;
pub mod the_experience;

pub use traits::{AiStrategy, BoardSnapshot};
pub use noob::NoobAi;
pub use player_ai::PlayerAi;
pub use killer::KillerAi;
pub use destroyer::DestroyerAi;
pub use the_experience::TheExperienceAi;

use crate::domain::player::AiLevel;

/// Instancia a estratégia de IA correta para o nível de dificuldade fornecido.
pub fn create_strategy(level: AiLevel, board_size: u8) -> Box<dyn AiStrategy> {
    match level {
        AiLevel::Noob        => Box::new(NoobAi::new()),
        AiLevel::Player      => Box::new(PlayerAi::new(board_size)),
        AiLevel::Killer      => Box::new(KillerAi::new(5_000)),
        AiLevel::Destroyer   => Box::new(DestroyerAi::new(5_000)),
        AiLevel::TheExperience => Box::new(TheExperienceAi::new()),
    }
}
