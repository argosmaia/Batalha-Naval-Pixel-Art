//! Módulo de animação — máquina de estados e sistema de animação.
//!
//! As animações rodam de forma independente da lógica de jogo (elas não bloqueiam o loop de jogo).
//! O `AnimationSystem` gerencia uma lista de animações ativas e as avança a cada
//! frame usando interpolação baseada em tempo.

use std::time::Duration;

/// O tipo de animação a ser reproduzida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnimationKind {
    Idle,
    Explosion,
    WaterSplash,
    Smoke,
    ShipSinking,
    RadarSweep,
    BombardmentShockwave,
}

/// Uma única instância ativa de animação.
#[derive(Debug, Clone)]
pub struct Animation {
    pub kind: AnimationKind,
    /// Posição no mundo (pixel).
    pub x: f32,
    pub y: f32,
    /// Duração total da animação.
    pub duration: Duration,
    /// Tempo decorrido desde o início.
    pub elapsed: Duration,
    /// Se a animação deve rodar em loop (repetir continuamente).
    pub looping: bool,
}

impl Animation {
    pub fn new(kind: AnimationKind, x: f32, y: f32, duration: Duration, looping: bool) -> Self {
        Self { kind, x, y, duration, elapsed: Duration::ZERO, looping }
    }

    /// Progresso normalizado [0.0, 1.0].
    pub fn progress(&self) -> f32 {
        if self.duration.is_zero() { return 1.0; }
        (self.elapsed.as_secs_f32() / self.duration.as_secs_f32()).min(1.0)
    }

    /// Retorna `true` se a animação tiver terminado (e não estiver em loop).
    pub fn is_finished(&self) -> bool {
        !self.looping && self.elapsed >= self.duration
    }
}

/// Gerencia todas as animações ativas.
pub struct AnimationSystem {
    active: Vec<Animation>,
}

impl AnimationSystem {
    pub fn new() -> Self {
        Self { active: Vec::new() }
    }

    /// Inicia uma nova animação.
    pub fn play(&mut self, anim: Animation) {
        self.active.push(anim);
    }

    /// Avança todas as animações em `dt` e remove as que já terminaram.
    pub fn update(&mut self, dt: Duration) {
        for anim in self.active.iter_mut() {
            anim.elapsed += dt;
            if anim.looping && anim.elapsed >= anim.duration {
                anim.elapsed -= anim.duration;
            }
        }
        self.active.retain(|a| !a.is_finished());
    }

    /// Fatia (slice) apenas de leitura das animações ativas (para o renderizador desenhar).
    pub fn animations(&self) -> &[Animation] {
        &self.active
    }

    /// Limpa todas as animações (ex: ao mudar de tela/cena).
    pub fn clear(&mut self) {
        self.active.clear();
    }
}

impl Default for AnimationSystem {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_animation_is_removed() {
        let mut sys = AnimationSystem::new();
        sys.play(Animation::new(
            AnimationKind::Explosion, 0.0, 0.0,
            Duration::from_millis(100), false,
        ));
        sys.update(Duration::from_millis(101));
        assert!(sys.animations().is_empty());
    }

    #[test]
    fn looping_animation_is_not_removed() {
        let mut sys = AnimationSystem::new();
        sys.play(Animation::new(
            AnimationKind::Idle, 0.0, 0.0,
            Duration::from_millis(100), true,
        ));
        sys.update(Duration::from_millis(150));
        assert_eq!(sys.animations().len(), 1);
    }
}
