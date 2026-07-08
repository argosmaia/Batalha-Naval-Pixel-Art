//! Módulo de animação — máquina de estados e sistema de animação baseado em frames de assets.
//!
//! O `AnimationSystem` gerencia uma lista de animações ativas e as avança a cada
//! frame usando delta time.

use std::time::Duration;

/// Uma única instância ativa de animação na tela.
#[derive(Debug, Clone)]
pub struct Animation {
    pub asset_name: String,
    /// Posição horizontal no mundo (pixel).
    pub x: f32,
    /// Posição vertical no mundo (pixel).
    pub y: f32,
    /// Largura para renderização.
    pub width: f32,
    /// Altura para renderização.
    pub height: f32,
    /// Quadros por segundo recomendado.
    pub fps: f32,
    /// Total de frames na sequência.
    pub frame_count: usize,
    /// Tempo decorrido desde o início do ciclo.
    pub elapsed: Duration,
    /// Se a animação deve repetir continuamente.
    pub looping: bool,
    /// Se o sprite precisa ser rotacionado 90 graus (para navios verticais se necessário).
    pub rotated: bool,
}

impl Animation {
    pub fn new(
        asset_name: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        fps: f32,
        frame_count: usize,
        looping: bool,
    ) -> Self {
        Self {
            asset_name,
            x,
            y,
            width,
            height,
            fps: if fps <= 0.0 { 24.0 } else { fps },
            frame_count,
            elapsed: Duration::ZERO,
            looping,
            rotated: false,
        }
    }

    /// Retorna o índice do quadro (frame) atual baseado no tempo decorrido.
    pub fn current_frame(&self) -> usize {
        if self.frame_count == 0 {
            return 0;
        }
        let frame_duration = 1.0 / self.fps;
        let elapsed_secs = self.elapsed.as_secs_f32();
        let frame_idx = (elapsed_secs / frame_duration) as usize;
        
        if self.looping {
            frame_idx % self.frame_count
        } else {
            frame_idx.min(self.frame_count - 1)
        }
    }

    /// Retorna `true` se a animação tiver terminado.
    pub fn is_finished(&self) -> bool {
        if self.looping {
            return false;
        }
        let total_duration = self.frame_count as f32 / self.fps;
        self.elapsed.as_secs_f32() >= total_duration
    }
}

/// Gerenciador de instâncias de animações na tela.
pub struct AnimationSystem {
    active: Vec<Animation>,
}

impl AnimationSystem {
    pub fn new() -> Self {
        Self { active: Vec::new() }
    }

    /// Dispara uma nova animação em tela.
    pub fn play(&mut self, anim: Animation) {
        self.active.push(anim);
    }

    /// Avança o tempo de todas as animações ativas e remove as que concluíram.
    pub fn update(&mut self, dt: Duration) {
        for anim in self.active.iter_mut() {
            anim.elapsed += dt;
            // Se estiver em loop e tiver completado o ciclo, reseta o tempo mantendo o resto.
            if anim.looping {
                let cycle = Duration::from_secs_f32(anim.frame_count as f32 / anim.fps);
                if anim.elapsed >= cycle && !cycle.is_zero() {
                    anim.elapsed = Duration::from_secs_f32(anim.elapsed.as_secs_f32() % cycle.as_secs_f32());
                }
            }
        }
        self.active.retain(|a| !a.is_finished());
    }

    pub fn animations(&self) -> &[Animation] {
        &self.active
    }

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
            "explosion".to_string(),
            0.0,
            0.0,
            32.0,
            32.0,
            10.0,
            10,
            false,
        ));
        sys.update(Duration::from_millis(1100)); // 1.1s > 1.0s total
        assert!(sys.animations().is_empty());
    }

    #[test]
    fn looping_animation_is_not_removed() {
        let mut sys = AnimationSystem::new();
        sys.play(Animation::new(
            "water".to_string(),
            0.0,
            0.0,
            32.0,
            32.0,
            10.0,
            10,
            true,
        ));
        sys.update(Duration::from_millis(1500));
        assert_eq!(sys.animations().len(), 1);
    }
}
