//! Módulo de renderização (Renderer) — porta de renderização e implementação nula (null).
//!
//! O trait `Renderer` é a fronteira entre a aplicação e os gráficos.
//! As camadas de domínio e aplicação nunca importam este módulo.
//!
//! Implementações concretas (ex: `PixelsRenderer` usando o crate `pixels`)
//! serão adicionadas na próxima fase.

use crate::domain::{board::Board, coordinate::Coordinate, game::Game};

/// A porta de renderização — implementada por renderizadores concretos.
pub trait Renderer: Send {
    /// Limpa o buffer de frames (frame buffer).
    fn clear(&mut self);
    /// Renderiza o estado completo do jogo.
    fn render_game(&mut self, game: &Game);
    /// Renderiza um único tabuleiro (usado para tela dividida e visualizações de debug).
    fn render_board(&mut self, board: &Board, offset_x: i32, offset_y: i32);
    /// Renderiza o realce de uma célula (hover, seleção, etc.).
    fn render_highlight(&mut self, coord: Coordinate, color: [u8; 4]);
    /// Apresenta o frame na tela.
    fn present(&mut self);
}

/// Um renderizador que não faz nada — usado em testes e modo headless.
pub struct NullRenderer;

impl Renderer for NullRenderer {
    fn clear(&mut self) {}
    fn render_game(&mut self, _game: &Game) {}
    fn render_board(&mut self, _board: &Board, _ox: i32, _oy: i32) {}
    fn render_highlight(&mut self, _coord: Coordinate, _color: [u8; 4]) {}
    fn present(&mut self) {}
}
