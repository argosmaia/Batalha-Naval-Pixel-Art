//! Módulo de áudio — porta de áudio e implementação nula (null).
//!
//! O trait `AudioSystem` abstrai toda a reprodução de som.
//! Implementações concretas (ex: `RodioAudio`) usarão o crate `rodio`.

/// Identificadores de efeitos sonoros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundEffect {
    Splash,
    Explosion,
    ShipSunk,
    RadarPing,
    Bombardment,
    Victory,
    Defeat,
    ButtonClick,
}

/// Porta do sistema de áudio.
pub trait AudioSystem: Send {
    /// Reproduz um efeito sonoro de disparo único (one-shot).
    fn play_sfx(&mut self, sfx: SoundEffect);
    /// Reproduz música de fundo (em loop).
    fn play_music(&mut self, path: &str);
    /// Interrompe a música de fundo.
    fn stop_music(&mut self);
    /// Ajusta o volume mestre [0.0 – 1.0].
    fn set_volume(&mut self, volume: f32);
    /// Silencia/ativa o áudio global.
    fn set_muted(&mut self, muted: bool);
}

/// Sistema de áudio nulo (null) — para testes e execução em modo headless.
pub struct NullAudio;

impl AudioSystem for NullAudio {
    fn play_sfx(&mut self, _: SoundEffect) {}
    fn play_music(&mut self, _: &str) {}
    fn stop_music(&mut self) {}
    fn set_volume(&mut self, _: f32) {}
    fn set_muted(&mut self, _: bool) {}
}
