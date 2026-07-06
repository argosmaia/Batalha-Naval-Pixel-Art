//! Configurações do jogo — carregadas de `configs/settings.json`.

use serde::{Deserialize, Serialize};
use crate::domain::player::AiLevel;

/// Todos os parâmetros configuráveis de uma sessão de jogo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSettings {
    /// Taxa de quadros por segundo (FPS) alvo para o loop de renderização.
    pub target_fps: u32,
    /// Timestep fixo para física/lógica em milissegundos.
    pub fixed_timestep_ms: u64,
    /// Volume mestre do áudio [0.0 – 1.0].
    pub master_volume: f32,
    /// Volume dos efeitos sonoros (SFX) [0.0 – 1.0].
    pub sfx_volume: f32,
    /// Volume da música [0.0 – 1.0].
    pub music_volume: f32,
    /// Indica se o áudio está silenciado.
    pub muted: bool,
    /// Dificuldade padrão da IA para jogos contra um jogador.
    pub default_ai_level: AiLevel,
    /// Número de simulações de Monte Carlo por turno para a IA Killer/Destroyer.
    pub monte_carlo_simulations: usize,
    /// Caminho do arquivo de banco de dados SQLite.
    pub db_path: String,
    /// Caminho do diretório de salvamento (saves).
    pub saves_dir: String,
    /// Habilita logs completos de debug.
    pub debug_mode: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            target_fps: 60,
            fixed_timestep_ms: 16,
            master_volume: 1.0,
            sfx_volume: 1.0,
            music_volume: 0.5,
            muted: false,
            default_ai_level: AiLevel::Player,
            monte_carlo_simulations: 5_000,
            db_path: "saves/battle_naval.db".to_string(),
            saves_dir: "saves".to_string(),
            debug_mode: false,
        }
    }
}
