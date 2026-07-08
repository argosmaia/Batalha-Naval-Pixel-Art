//! Módulo de renderização (Renderer) — implementações e layout.
//!
//! O trait `Renderer` é a fronteira entre a aplicação e os gráficos.
//! Fornecemos `NullRenderer` para modo terminal/headless e `PixelsRenderer` para modo gráfico real.

pub mod font;

use crate::domain::{board::Board, coordinate::Coordinate, game::Game, ship::ShipKind, board::CellState};
use crate::assets::{Sprite, AssetManager};
use pixels::{Pixels, SurfaceTexture};
use winit::window::Window;

#[derive(Clone, Copy, Debug)]
pub struct WorldPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ScreenPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub center: Coordinate,
    pub radius: u8,
}

/// Representa a geometria e mapeamento de coordenadas de um tabuleiro de jogo.
pub struct BoardLayout {
    pub origin: WorldPosition,
    pub tile_size: u32,
    pub width: usize,
    pub height: usize,
}

impl BoardLayout {
    pub fn new(x: f32, y: f32, tile_size: u32) -> Self {
        Self {
            origin: WorldPosition { x, y },
            tile_size,
            width: 10,
            height: 10,
        }
    }

    /// Traduz posição de tela para coordenada de grade, considerando a câmera.
    pub fn screen_to_cell(&self, screen: ScreenPosition, camera: &Camera) -> Option<Coordinate> {
        let world_x = (screen.x - camera.x) / camera.zoom;
        let world_y = (screen.y - camera.y) / camera.zoom;
        
        let dx = world_x - self.origin.x;
        let dy = world_y - self.origin.y;
        
        if dx < 0.0 || dy < 0.0 {
            return None;
        }
        let col = (dx / self.tile_size as f32) as i32;
        let row = (dy / self.tile_size as f32) as i32;
        
        if col >= 0 && col < self.width as i32 && row >= 0 && row < self.height as i32 {
            Coordinate::new(col as u8, row as u8).ok()
        } else {
            None
        }
    }

    /// Retorna a caixa delimitadora (Rect) de uma célula de grade.
    pub fn cell_to_world_rect(&self, coord: Coordinate) -> Rect {
        Rect {
            x: self.origin.x + (coord.col() as f32 * self.tile_size as f32),
            y: self.origin.y + (coord.row() as f32 * self.tile_size as f32),
            w: self.tile_size as f32,
            h: self.tile_size as f32,
        }
    }

    /// Retorna a caixa delimitadora (Rect) de uma área de radar/bombardeio.
    pub fn area_to_world_rect(&self, area: Area) -> Rect {
        let min_col = (area.center.col() as i16 - area.radius as i16).max(0) as u8;
        let max_col = (area.center.col() as i16 + area.radius as i16).min(self.width as i16 - 1) as u8;
        let min_row = (area.center.row() as i16 - area.radius as i16).max(0) as u8;
        let max_row = (area.center.row() as i16 + area.radius as i16).min(self.height as i16 - 1) as u8;
        
        let x = self.origin.x + (min_col as f32 * self.tile_size as f32);
        let y = self.origin.y + (min_row as f32 * self.tile_size as f32);
        let w = ((max_col - min_col + 1) as f32) * self.tile_size as f32;
        let h = ((max_row - min_row + 1) as f32) * self.tile_size as f32;
        
        Rect { x, y, w, h }
    }
}

/// A porta de renderização — implementada por renderizadores concretos.
pub trait Renderer: Send {
    /// Limpa o buffer de frames (frame buffer).
    fn clear(&mut self);
    /// Renderiza o estado completo do jogo.
    fn render_game(&mut self, game: &Game);
    /// Renderiza um único tabuleiro.
    fn render_board(&mut self, board: &Board, offset_x: i32, offset_y: i32);
    /// Renderiza o realce de uma célula (hover, seleção, etc.).
    fn render_highlight(&mut self, coord: Coordinate, color: [u8; 4]);
    /// Apresenta o frame na tela.
    fn present(&mut self);

    // Primitivas adicionais para UI
    fn draw_text(&mut self, text: &str, x: i32, y: i32, color: [u8; 4], scale: u32);
    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]);
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]);
}

/// Um renderizador que não faz nada — usado em testes e modo headless.
pub struct NullRenderer;

impl Renderer for NullRenderer {
    fn clear(&mut self) {}
    fn render_game(&mut self, _game: &Game) {}
    fn render_board(&mut self, _board: &Board, _ox: i32, _oy: i32) {}
    fn render_highlight(&mut self, _coord: Coordinate, _color: [u8; 4]) {}
    fn present(&mut self) {}
    fn draw_text(&mut self, _text: &str, _x: i32, _y: i32, _color: [u8; 4], _scale: u32) {}
    fn draw_rect(&mut self, _x: i32, _y: i32, _w: i32, _h: i32, _color: [u8; 4]) {}
    fn fill_rect(&mut self, _x: i32, _y: i32, _w: i32, _h: i32, _color: [u8; 4]) {}
}

/// Renderizador Gráfico Concreto usando pixels e winit.
pub struct PixelsRenderer {
    pixels: Pixels,
    width: u32,
    height: u32,
    pub asset_manager: Option<std::sync::Arc<AssetManager>>,
}

impl PixelsRenderer {
    pub fn new(window: &Window, width: u32, height: u32) -> Result<Self, anyhow::Error> {
        let size = window.inner_size();
        let surface_texture = SurfaceTexture::new(size.width, size.height, window);
        let pixels = Pixels::new(width, height, surface_texture)?;
        Ok(Self {
            pixels,
            width,
            height,
            asset_manager: None,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), anyhow::Error> {
        self.pixels.resize_surface(width, height)?;
        Ok(())
    }

    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }

    pub fn frame_mut(&mut self) -> &mut [u8] {
        self.pixels.frame_mut()
    }

    /// Mescla um pixel de origem (RGBA) com um destino usando alpha blending padrão.
    #[inline(always)]
    fn blend_pixel(dest: &mut [u8], src: &[u8]) {
        let alpha = src[3] as f32 / 255.0;
        if alpha <= 0.0 {
            return;
        }
        if alpha >= 1.0 {
            dest[0] = src[0];
            dest[1] = src[1];
            dest[2] = src[2];
            dest[3] = src[3];
            return;
        }
        let inv_alpha = 1.0 - alpha;
        dest[0] = (src[0] as f32 * alpha + dest[0] as f32 * inv_alpha) as u8;
        dest[1] = (src[1] as f32 * alpha + dest[1] as f32 * inv_alpha) as u8;
        dest[2] = (src[2] as f32 * alpha + dest[2] as f32 * inv_alpha) as u8;
        dest[3] = 255;
    }

    /// Altera a cor de um único pixel no framebuffer.
    pub fn draw_pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
        let frame = self.pixels.frame_mut();
        Self::blend_pixel(&mut frame[idx..idx + 4], &color);
    }

    /// Limpa o framebuffer com uma cor específica.
    pub fn clear_with_color(&mut self, color: [u8; 4]) {
        let frame = self.pixels.frame_mut();
        for chunk in frame.chunks_exact_mut(4) {
            chunk[0] = color[0];
            chunk[1] = color[1];
            chunk[2] = color[2];
            chunk[3] = color[3];
        }
    }

    /// Renderiza um sprite rotacionado e escalado para a tela.
    pub fn draw_sprite_scaled(
        &mut self,
        sprite: &Sprite,
        x: i32,
        y: i32,
        dw: u32,
        dh: u32,
        rotated: bool,
    ) {
        let frame_buf = self.pixels.frame_mut();
        let sw = sprite.width;
        let sh = sprite.height;
        
        let rot_w = if rotated { sh } else { sw };
        let rot_h = if rotated { sw } else { sh };

        for dy in 0..dh {
            let screen_y = y + dy as i32;
            if screen_y < 0 || screen_y >= self.height as i32 {
                continue;
            }
            for dx in 0..dw {
                let screen_x = x + dx as i32;
                if screen_x < 0 || screen_x >= self.width as i32 {
                    continue;
                }

                let rx = (dx as f32 * rot_w as f32 / dw as f32) as u32;
                let ry = (dy as f32 * rot_h as f32 / dh as f32) as u32;
                let rx = rx.min(rot_w - 1);
                let ry = ry.min(rot_h - 1);

                let (orig_x, orig_y) = if rotated {
                    (ry, sh - 1 - rx)
                } else {
                    (rx, ry)
                };

                let src_idx = ((orig_y * sw + orig_x) * 4) as usize;
                if src_idx + 4 <= sprite.pixels.len() {
                    let src_pixel = &sprite.pixels[src_idx..src_idx + 4];
                    let dest_idx = ((screen_y as u32 * self.width + screen_x as u32) * 4) as usize;
                    if dest_idx + 4 <= frame_buf.len() {
                        Self::blend_pixel(&mut frame_buf[dest_idx..dest_idx + 4], src_pixel);
                    }
                }
            }
        }
    }

    /// Desenha o tabuleiro estático do jogo (grade board_size x board_size).
    pub fn draw_board_grid(&mut self, offset_x: i32, offset_y: i32, tile_size: i32, board_size: u8) {
        let color = [40, 70, 110, 255]; // Azul marinho suave para as linhas de grade
        let board_px = board_size as i32 * tile_size;

        // Linhas horizontais e verticais
        for i in 0..=board_size {
            let pos = i as i32 * tile_size;
            self.draw_rect(offset_x, offset_y + pos, board_px, 1, color);
            self.draw_rect(offset_x + pos, offset_y, 1, board_px, color);
        }

        // Desenha coordenadas nas laterais
        let font_color = [150, 190, 230, 255];
        for col in 0..board_size {
            let col_letter = (b'A' + col) as char;
            let mut buf = [0u8; 4];
            let s = col_letter.encode_utf8(&mut buf);
            self.draw_text(s, offset_x + col as i32 * tile_size + tile_size/2 - 4, offset_y - 12, font_color, 1);
        }
        for row in 0..board_size {
            let s = format!("{}", row + 1);
            self.draw_text(&s, offset_x - 18, offset_y + row as i32 * tile_size + tile_size/2 - 4, font_color, 1);
        }
    }

    /// Renderiza todos os navios de um tabuleiro.
    pub fn draw_board_ships(&mut self, board: &Board, offset_x: i32, offset_y: i32, tile_size: i32, asset_manager: &AssetManager) {
        for ship in board.ships() {
            let name = match ship.kind() {
                ShipKind::Carrier => "porta_avioes",
                ShipKind::Battleship => "cargueiro",
                ShipKind::Submarine => "submarino",
                ShipKind::Cruiser => "contratorpedeiro",
                ShipKind::Destroyer => "navio_tanque",
            };

            let positions = ship.positions();
            if positions.is_empty() {
                continue;
            }

            let is_vertical = if positions.len() < 2 {
                false
            } else {
                positions[0].col() == positions[1].col()
            };

            // Determina a primeira coordenada do navio
            let origin = positions[0];
            let ship_px = offset_x + origin.col() as i32 * tile_size;
            let ship_py = offset_y + origin.row() as i32 * tile_size;

            let ship_w = if is_vertical { tile_size as u32 } else { (ship.kind().size() as i32 * tile_size) as u32 };
            let ship_h = if is_vertical { (ship.kind().size() as i32 * tile_size) as u32 } else { tile_size as u32 };

            // Tenta obter sprite base vertical ou rotaciona horizontal
            let base_name = if is_vertical {
                let vert_key = format!("{}_base_vertical", name);
                if asset_manager.sprites.contains_key(&vert_key) {
                    vert_key
                } else {
                    format!("{}_base", name)
                }
            } else {
                format!("{}_base", name)
            };

            let rotated_for_draw = is_vertical && base_name.ends_with("_base");

            if let Some(sprite) = asset_manager.get_sprite(&base_name) {
                self.draw_sprite_scaled(sprite, ship_px, ship_py, ship_w, ship_h, rotated_for_draw);
            } else {
                // Fallback retângulo se não houver asset
                self.fill_rect(ship_px, ship_py, ship_w as i32, ship_h as i32, [128, 128, 128, 150]);
            }

            // Desenha overlays de dano
            for (idx, coord) in positions.iter().enumerate() {
                if ship.hit_positions().contains(coord) {
                    let cell_idx = idx + 1;
                    let overlay_key = format!("{}_damage_{}", name, cell_idx);
                    if let Some(overlay_sprite) = asset_manager.get_sprite(&overlay_key) {
                        self.draw_sprite_scaled(overlay_sprite, ship_px, ship_py, ship_w, ship_h, rotated_for_draw);
                    }
                }
            }
        }
    }

    /// Desenha os status de acertos e erros (CellState).
    pub fn draw_board_states(&mut self, board: &Board, offset_x: i32, offset_y: i32, tile_size: i32, asset_manager: &AssetManager) {
        let size = board.size();
        for row in 0..size {
            for col in 0..size {
                let coord = Coordinate::new_unchecked(col, row);
                let state = board.cell(coord);
                let cx = offset_x + col as i32 * tile_size;
                let cy = offset_y + row as i32 * tile_size;

                match state {
                    CellState::Missed => {
                        // Desenha ícone de erro em água ou circulo
                        if let Some((frames, _)) = asset_manager.get_animation("water_splash") {
                            // Se for animação estática, pegamos o último frame
                            let sprite = &frames[frames.len() - 1];
                            self.draw_sprite_scaled(sprite, cx, cy, tile_size as u32, tile_size as u32, false);
                        } else if let Some(frames) = asset_manager.get_animation("icons").map(|(f, _)| f) {
                            if frames.len() > 7 {
                                self.draw_sprite_scaled(&frames[7], cx, cy, tile_size as u32, tile_size as u32, false); // icon_water_miss
                            }
                        } else {
                            self.fill_rect(cx + tile_size/3, cy + tile_size/3, tile_size/3, tile_size/3, [100, 150, 255, 200]);
                        }
                    }
                    CellState::Hit => {
                        // Desenha ícone de acerto/fogo ou cruz
                        if let Some(frames) = asset_manager.get_animation("icons").map(|(f, _)| f) {
                            if frames.len() > 8 {
                                self.draw_sprite_scaled(&frames[8], cx, cy, tile_size as u32, tile_size as u32, false); // icon_hit
                            }
                        } else {
                            self.fill_rect(cx + tile_size/3, cy + tile_size/3, tile_size/3, tile_size/3, [255, 50, 50, 200]);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

impl Renderer for PixelsRenderer {
    fn clear(&mut self) {
        // Limpa com azul-escuro oceano retro clássico
        self.clear_with_color([8, 16, 32, 255]);
    }

    fn render_game(&mut self, game: &Game) {
        let asset_mgr_opt = self.asset_manager.clone();
        let empty_mgr = AssetManager::new();
        let asset_mgr = asset_mgr_opt.as_deref().unwrap_or(&empty_mgr);

        let size1 = game.player_one.board.size();
        let size2 = game.player_two.board.size();

        // Desenha tabuleiros Player 1 (esquerdo) e Player 2 (direito)
        // Player 1
        self.draw_board_grid(60, 100, 32, size1);
        self.draw_board_ships(&game.player_one.board, 60, 100, 32, asset_mgr);
        self.draw_board_states(&game.player_one.board, 60, 100, 32, asset_mgr);

        // Player 2
        self.draw_board_grid(580, 100, 32, size2);
        // Não desenhamos os navios inimigos a menos que o jogo tenha terminado
        if game.phase == crate::domain::game::GamePhase::Finished {
            self.draw_board_ships(&game.player_two.board, 580, 100, 32, asset_mgr);
        }
        self.draw_board_states(&game.player_two.board, 580, 100, 32, asset_mgr);
    }

    fn render_board(&mut self, board: &Board, offset_x: i32, offset_y: i32) {
        let asset_mgr_opt = self.asset_manager.clone();
        let empty_mgr = AssetManager::new();
        let asset_mgr = asset_mgr_opt.as_deref().unwrap_or(&empty_mgr);

        let size = board.size();
        self.draw_board_grid(offset_x, offset_y, 32, size);
        self.draw_board_ships(board, offset_x, offset_y, 32, asset_mgr);
        self.draw_board_states(board, offset_x, offset_y, 32, asset_mgr);
    }

    fn render_highlight(&mut self, coord: Coordinate, color: [u8; 4]) {
        // assume que desenhamos no tabuleiro esquerdo
        let x = 60 + coord.col() as i32 * 32;
        let y = 100 + coord.row() as i32 * 32;
        self.fill_rect(x, y, 32, 32, color);
    }

    fn present(&mut self) {
        if let Err(e) = self.pixels.render() {
            log::error!("[Renderizador] Erro no render: {:?}", e);
        }
    }

    /// Desenha texto pixel art formatado diretamente no framebuffer.
    fn draw_text(&mut self, text: &str, x: i32, y: i32, color: [u8; 4], scale: u32) {
        let mut cur_x = x;
        let font_w = font::FONT_WIDTH as i32 * scale as i32;
        let _font_h = font::FONT_HEIGHT as i32 * scale as i32;

        for c in text.chars() {
            if c == '\n' {
                // não suportado diretamente aqui
                continue;
            }
            let bitmap = font::get_char_bitmap(c);
            for row in 0..8 {
                let row_bits = bitmap[row];
                let py = y + row as i32 * scale as i32;
                if py < 0 || py >= self.height as i32 {
                    continue;
                }
                for col in 0..8 {
                    let px = cur_x + col as i32 * scale as i32;
                    if px < 0 || px >= self.width as i32 {
                        continue;
                    }
                    // O bit mais significativo representa a coluna 0
                    if (row_bits & (0x80 >> col)) != 0 {
                        // Desenha pixel escalado
                        for dy in 0..scale as i32 {
                            for dx in 0..scale as i32 {
                                self.draw_pixel(px + dx, py + dy, color);
                            }
                        }
                    }
                }
            }
            cur_x += font_w + (1 * scale as i32); // Espaçamento entre caracteres
        }
    }

    /// Desenha o contorno de um retângulo.
    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        for dx in 0..w {
            self.draw_pixel(x + dx, y, color);
            self.draw_pixel(x + dx, y + h - 1, color);
        }
        for dy in 0..h {
            self.draw_pixel(x, y + dy, color);
            self.draw_pixel(x + w - 1, y + dy, color);
        }
    }

    /// Preenche um retângulo sólido.
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        for dy in 0..h {
            let py = y + dy;
            if py < 0 || py >= self.height as i32 {
                continue;
            }
            for dx in 0..w {
                let px = x + dx;
                if px < 0 || px >= self.width as i32 {
                    continue;
                }
                self.draw_pixel(px, py, color);
            }
        }
    }
}
