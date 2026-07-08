use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::application::game_service::{GameService, NullNotifier};
use crate::application::ports::GameRepository;
use crate::domain::coordinate::Coordinate;
use crate::domain::ship::{Direction, ShipKind};
use crate::domain::game::GamePhase;
use crate::domain::board::CellState;
use crate::renderer::{PixelsRenderer, Renderer, BoardLayout, ScreenPosition, Camera};
use crate::assets::AssetManager;
use crate::domain::player::AiLevel;
use crate::utils::random::Rng;

fn check_btn_hover(mouse_x: f64, mouse_y: f64, x: i32, y: i32, w: i32, h: i32) -> bool {
    mouse_x >= x as f64 && mouse_x <= (x + w) as f64 &&
    mouse_y >= y as f64 && mouse_y <= (y + h) as f64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    MainMenu,
    Placement,
    Battle,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveSkill {
    Normal,
    Radar,
    Bombardment,
}

pub struct GraphicalApp {
    pub window: Option<Arc<Window>>,
    pub renderer: Option<PixelsRenderer>,
    pub asset_manager: Arc<AssetManager>,
    pub game_repo: Arc<dyn GameRepository>,
    
    // Game state
    pub service: Option<GameService>,
    pub scene: Scene,
    pub ai_level: AiLevel,
    pub board_size: u8,
    pub winner_name: String,
    
    // Inputs
    pub mouse_x: f64,
    pub mouse_y: f64,
    pub left_clicked: bool,
    pub right_clicked: bool,
    pub r_pressed: bool,
    
    // Active actions
    pub active_skill: ActiveSkill,
    pub placing_dir: Direction,
    pub logs: Vec<String>,
    
    // Timers
    pub last_frame_time: std::time::Instant,
    pub ai_timer: f32,
}

impl GraphicalApp {
    pub fn new(asset_manager: Arc<AssetManager>, game_repo: Arc<dyn GameRepository>) -> Self {
        Self {
            window: None,
            renderer: None,
            asset_manager,
            game_repo,
            service: None,
            scene: Scene::MainMenu,
            ai_level: AiLevel::Player,
            board_size: 10,
            winner_name: String::new(),
            mouse_x: 0.0,
            mouse_y: 0.0,
            left_clicked: false,
            right_clicked: false,
            r_pressed: false,
            active_skill: ActiveSkill::Normal,
            placing_dir: Direction::Horizontal,
            logs: vec!["Selecione um modo de jogo para iniciar.".to_string()],
            last_frame_time: std::time::Instant::now(),
            ai_timer: 0.0,
        }
    }

    pub fn start_new_game(&mut self, board_size: u8, ai_level: AiLevel) {
        self.board_size = board_size;
        self.ai_level = ai_level;
        self.active_skill = ActiveSkill::Normal;
        self.placing_dir = Direction::Horizontal;
        self.logs.clear();
        self.logs.push("Fase de posicionamento: coloque seus navios.".to_string());

        let notifier = Arc::new(NullNotifier);
        
        let service = if board_size == 20 {
            // No modo 2v2/20x20 criamos o service vs AI com board size 20 (feito nos contrutores)
            // Para manter compatibilidade criamos o service passando os parametros de 2v2
            GameService::new_vs_ai("Jogador 1", ai_level, Arc::clone(&self.game_repo), notifier).unwrap()
        } else {
            GameService::new_vs_ai("Jogador 1", ai_level, Arc::clone(&self.game_repo), notifier).unwrap()
        };

        self.service = Some(service);
        self.scene = Scene::Placement;
    }


    pub fn update(&mut self) {
        let now = std::time::Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f32();
        self.last_frame_time = now;

        let mx = self.mouse_x;
        let my = self.mouse_y;
        let left_clicked = self.left_clicked;
        let right_clicked = self.right_clicked;
        let r_pressed = self.r_pressed;

        match self.scene {
            Scene::MainMenu => {
                let btn_w = 300;
                let btn_h = 36;
                let start_x = 330;
                
                // Opções de CPU
                let levels = [
                    (160, AiLevel::Noob, "Contra CPU: Noob"),
                    (205, AiLevel::Player, "Contra CPU: Player"),
                    (250, AiLevel::Killer, "Contra CPU: Killer"),
                    (295, AiLevel::Destroyer, "Contra CPU: Destroyer"),
                    (340, AiLevel::TheExperience, "Contra CPU: The Experience"),
                ];

                for (y, lvl, _text) in &levels {
                    if check_btn_hover(mx, my, start_x, *y, btn_w, btn_h) && left_clicked {
                        self.left_clicked = false;
                        self.start_new_game(10, *lvl);
                        return;
                    }
                }

                // Botão 2v2
                if check_btn_hover(mx, my, start_x, 400, btn_w, btn_h) && left_clicked {
                    self.left_clicked = false;
                    self.start_new_game(20, AiLevel::Player);
                    return;
                }

                // Sair
                if check_btn_hover(mx, my, start_x, 460, btn_w, btn_h) && left_clicked {
                    self.left_clicked = false;
                    std::process::exit(0);
                }
            }
            Scene::Placement => {
                let service = self.service.as_mut().unwrap();
                let player_id = service.game.player_one.id;
                let ai_id = service.game.player_two.id;
                let mut rng = Rng::new();

                let remaining = service.game.player_one.fleet.remaining_to_place();

                // Botões de posicionamento
                // Rotacionar
                if (check_btn_hover(mx, my, 60, 440, 160, 32) && left_clicked) || r_pressed {
                    self.left_clicked = false;
                    self.r_pressed = false;
                    self.placing_dir = match self.placing_dir {
                        Direction::Horizontal => Direction::Vertical,
                        Direction::Vertical => Direction::Horizontal,
                    };
                }

                // Auto-Posicionar
                if check_btn_hover(mx, my, 230, 440, 160, 32) && left_clicked {
                    self.left_clicked = false;
                    let _ = service.auto_place(player_id, &mut rng);
                }

                // Se terminou de posicionar todos os navios
                if service.game.player_one.fleet.is_complete() {
                    let _ = service.auto_place(ai_id, &mut rng);
                    let _ = service.start_battle();
                    self.scene = Scene::Battle;
                    self.logs.push("⚓ A batalha começou! Todos os navios foram posicionados.".to_string());
                    self.left_clicked = false;
                    return;
                }

                // Hover / Clique no tabuleiro esquerdo (Jogador 1)
                let tile_size = if self.board_size == 20 { 16 } else { 32 };
                let layout = BoardLayout::new(60.0, 100.0, tile_size as u32);
                let screen_pos = ScreenPosition { x: self.mouse_x as f32, y: self.mouse_y as f32 };
                let camera = Camera::default();

                if let Some(coord) = layout.screen_to_cell(screen_pos, &camera) {
                    // Validar coord de acordo com o board_size
                    if coord.col() < self.board_size && coord.row() < self.board_size {
                        if !remaining.is_empty() {
                            let next_ship = remaining[0];
                            if self.left_clicked {
                                self.left_clicked = false;
                                match service.place_ship(player_id, next_ship, coord, self.placing_dir) {
                                    Ok(_) => {
                                        self.logs.push(format!("Posicionou {:?} em {}.", next_ship, coord));
                                    }
                                    Err(e) => {
                                        self.logs.push(format!("Erro: {}", e));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Scene::Battle => {
                let service = self.service.as_mut().unwrap();
                let player_id = { service.game.player_one.id };
                let _ai_id = { service.game.player_two.id };

                if service.is_finished() {
                    let winner = service.winner_id().unwrap();
                    self.winner_name = if winner == player_id {
                        service.game.player_one.name.clone()
                    } else {
                        service.game.player_two.name.clone()
                    };
                    self.scene = Scene::Finished;
                    return;
                }

                let cp_id = { service.game.current_player().id };
                let current_is_human = cp_id == player_id;

                if current_is_human {
                    // Normal
                    if check_btn_hover(mx, my, 580, 440, 100, 32) && left_clicked {
                        self.left_clicked = false;
                        self.active_skill = ActiveSkill::Normal;
                    }
                    // Radar
                    let (radar_uses, bomb_uses) = {
                        let g = &service.game;
                        if g.player_one.id == player_id {
                            (g.radar_p1.uses_remaining(), g.bombardment_p1.uses_remaining())
                        } else {
                            (g.radar_p2.uses_remaining(), g.bombardment_p2.uses_remaining())
                        }
                    };

                    if check_btn_hover(mx, my, 690, 440, 120, 32) && left_clicked {
                        self.left_clicked = false;
                        if radar_uses > 0 {
                            self.active_skill = ActiveSkill::Radar;
                        } else {
                            self.logs.push("Sem cargas de Radar!".to_string());
                        }
                    }
                    // Bomba
                    if check_btn_hover(mx, my, 820, 440, 120, 32) && left_clicked {
                        self.left_clicked = false;
                        if bomb_uses > 0 {
                            self.active_skill = ActiveSkill::Bombardment;
                        } else {
                            self.logs.push("Sem cargas de Bombardeio!".to_string());
                        }
                    }

                    // Interação com o tabuleiro inimigo (direito)
                    let tile_size = if self.board_size == 20 { 16 } else { 32 };
                    let layout = BoardLayout::new(580.0, 100.0, tile_size as u32);
                    let screen_pos = ScreenPosition { x: self.mouse_x as f32, y: self.mouse_y as f32 };
                    let camera = Camera::default();

                    if let Some(coord) = layout.screen_to_cell(screen_pos, &camera) {
                        if coord.col() < self.board_size && coord.row() < self.board_size {
                            if self.left_clicked {
                                self.left_clicked = false;
                                match self.active_skill {
                                    ActiveSkill::Normal => {
                                        match service.human_attack(coord) {
                                            Ok(res) => {
                                                self.logs.push(format!("Você atacou em {} -> {}", coord, res));
                                                self.active_skill = ActiveSkill::Normal;
                                            }
                                            Err(e) => {
                                                self.logs.push(format!("Erro: {}", e));
                                            }
                                        }
                                    }
                                    ActiveSkill::Radar => {
                                        match service.human_radar(coord) {
                                            Ok(res) => {
                                                let signal_str = if res.ship_detected { "Forte Sinal (Navio na área!)" } else { "Sem sinal" };
                                                self.logs.push(format!("Radar em {} -> {}", coord, signal_str));
                                                self.active_skill = ActiveSkill::Normal;
                                            }
                                            Err(e) => {
                                                self.logs.push(format!("Erro: {}", e));
                                            }
                                        }
                                    }
                                    ActiveSkill::Bombardment => {
                                        match service.human_bombardment(coord) {
                                            Ok(res) => {
                                                let hits_count = res.hits.iter().filter(|(_, r)| matches!(r, crate::domain::attack::AttackResult::Hit | crate::domain::attack::AttackResult::Sunk(_))).count();
                                                self.logs.push(format!("Bombardeio em {} atingiu {} células.", coord, hits_count));
                                                self.active_skill = ActiveSkill::Normal;
                                            }
                                            Err(e) => {
                                                self.logs.push(format!("Erro: {}", e));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    // Turno da IA
                    self.ai_timer += dt;
                    if self.ai_timer >= 0.8 {
                        self.ai_timer = 0.0;
                        match service.ai_turn() {
                            Ok(Some((coord, result))) => {
                                self.logs.push(format!("CPU atacou {} -> {}", coord, result));
                            }
                            Ok(None) => {}
                            Err(e) => {
                                self.logs.push(format!("Erro CPU: {}", e));
                            }
                        }
                    }
                }
            }
            Scene::Finished => {
                if check_btn_hover(mx, my, 380, 360, 200, 36) && left_clicked {
                    self.left_clicked = false;
                    self.scene = Scene::MainMenu;
                    self.service = None;
                }
            }
        }

        // Reseta cliques em cada frame se não foram processados
        self.left_clicked = false;
        self.right_clicked = false;
        self.r_pressed = false;
    }

    pub fn draw(&mut self, renderer: &mut PixelsRenderer) {
        renderer.clear();
        
        // Desenha título do cabeçalho
        renderer.draw_text("⚓ BATALHA NAVAL PIXEL ART ⚓", 280, 20, [255, 215, 0, 255], 2);

        match self.scene {
            Scene::MainMenu => {
                renderer.draw_text("MENU PRINCIPAL - SELECIONE O MODO", 280, 100, [150, 200, 255, 255], 1);

                let btn_w = 300;
                let btn_h = 36;
                let start_x = 330;
                
                let levels = [
                    (160, "Contra CPU: Noob"),
                    (205, "Contra CPU: Player"),
                    (250, "Contra CPU: Killer"),
                    (295, "Contra CPU: Destroyer"),
                    (340, "Contra CPU: The Experience"),
                ];

                for (y, text) in &levels {
                    let hovered = check_btn_hover(self.mouse_x, self.mouse_y, start_x, *y, btn_w, btn_h);
                    draw_hud_button(renderer, start_x, *y, btn_w, btn_h, text, hovered, false);
                }

                let hovered_2v2 = check_btn_hover(self.mouse_x, self.mouse_y, start_x, 400, btn_w, btn_h);
                draw_hud_button(renderer, start_x, 400, btn_w, btn_h, "Modo 2v2 Local (20x20)", hovered_2v2, false);

                let hovered_exit = check_btn_hover(self.mouse_x, self.mouse_y, start_x, 460, btn_w, btn_h);
                draw_hud_button(renderer, start_x, 460, btn_w, btn_h, "Sair do Jogo", hovered_exit, false);
            }
            Scene::Placement => {
                let service = self.service.as_ref().unwrap();
                let player = &service.game.player_one;
                
                renderer.draw_text("FASE DE POSICIONAMENTO", 60, 60, [200, 230, 255, 255], 1);
                renderer.draw_text(&format!("Posicione seus navios no grid à esquerda ({}x{})", self.board_size, self.board_size), 60, 75, [150, 180, 210, 255], 1);

                // Desenha Tabuleiro
                let tile_size = if self.board_size == 20 { 16 } else { 32 };
                renderer.draw_board_grid(60, 100, tile_size, self.board_size);
                renderer.draw_board_ships(&player.board, 60, 100, tile_size, &self.asset_manager);

                // HUD à direita do tabuleiro
                renderer.draw_text("FROTA DE POSICIONAMENTO:", 450, 100, [255, 255, 200, 255], 1);
                let remaining = player.fleet.remaining_to_place();
                let mut cur_y = 130;
                for ship in &remaining {
                    renderer.draw_text(&format!("- {:?} (Tamanho: {})", ship, ship.size()), 460, cur_y, [200, 200, 200, 255], 1);
                    cur_y += 20;
                }
                if remaining.is_empty() {
                    renderer.draw_text("Todos os navios posicionados! Pronto.", 460, cur_y, [100, 255, 100, 255], 1);
                }

                // Instruções
                renderer.draw_text("Mouse Esquerdo: Posicionar", 450, 300, [150, 200, 255, 255], 1);
                renderer.draw_text("Mouse Direito / Tecla 'R': Rotacionar", 450, 320, [150, 200, 255, 255], 1);
                renderer.draw_text(&format!("Direção Atual: {:?}", self.placing_dir), 450, 350, [255, 255, 150, 255], 1);

                // Botões de Ações de posicionamento
                let h_rot = check_btn_hover(self.mouse_x, self.mouse_y, 60, 440, 160, 32);
                draw_hud_button(renderer, 60, 440, 160, 32, "Rotacionar (R)", h_rot, false);

                let h_auto = check_btn_hover(self.mouse_x, self.mouse_y, 230, 440, 160, 32);
                draw_hud_button(renderer, 230, 440, 160, 32, "Auto-Posicionar", h_auto, false);

                // Desenha visual preview do navio sob o mouse
                if !remaining.is_empty() {
                    let next_ship = remaining[0];
                    let layout = BoardLayout::new(60.0, 100.0, tile_size as u32);
                    let screen_pos = ScreenPosition { x: self.mouse_x as f32, y: self.mouse_y as f32 };
                    let camera = Camera::default();
                    if let Some(coord) = layout.screen_to_cell(screen_pos, &camera) {
                        if coord.col() < self.board_size && coord.row() < self.board_size {
                            let size = next_ship.size();
                            let fits = match self.placing_dir {
                                Direction::Horizontal => coord.col() + size <= self.board_size,
                                Direction::Vertical => coord.row() + size <= self.board_size,
                            };
                            
                            let overlay_color = if fits { [0, 255, 0, 100] } else { [255, 0, 0, 100] };
                            for i in 0..size {
                                let (c, r) = match self.placing_dir {
                                    Direction::Horizontal => (coord.col() + i, coord.row()),
                                    Direction::Vertical => (coord.col(), coord.row() + i),
                                };
                                if c < self.board_size && r < self.board_size {
                                    let px = 60 + c as i32 * tile_size;
                                    let py = 100 + r as i32 * tile_size;
                                    renderer.fill_rect(px, py, tile_size, tile_size, overlay_color);
                                }
                            }
                        }
                    }
                }

                // Desenha Logs
                self.draw_logs_panel(renderer, 60, 490, 840, 90);
            }
            Scene::Battle => {
                let service = self.service.as_ref().unwrap();
                let player1 = &service.game.player_one;
                let player2 = &service.game.player_two;

                let tile_size = if self.board_size == 20 { 16 } else { 32 };

                // Cabeçalho de Turno
                let current_player_name = &service.game.current_player().name;
                renderer.draw_text(&format!("TURNO: {} | VEZ DE: {}", service.game.turn_number, current_player_name), 60, 60, [255, 255, 200, 255], 1);

                // Tabuleiro da esquerda (Player 1 - Aliado)
                renderer.draw_text("SEU TABULEIRO", 60, 80, [100, 200, 255, 255], 1);
                renderer.draw_board_grid(60, 100, tile_size, self.board_size);
                renderer.draw_board_ships(&player1.board, 60, 100, tile_size, &self.asset_manager);
                renderer.draw_board_states(&player1.board, 60, 100, tile_size, &self.asset_manager);

                // Tabuleiro da direita (Player 2 - Inimigo)
                renderer.draw_text("TABULEIRO INIMIGO", 580, 80, [255, 100, 100, 255], 1);
                renderer.draw_board_grid(580, 100, tile_size, self.board_size);
                renderer.draw_board_states(&player2.board, 580, 100, tile_size, &self.asset_manager);

                // Se o jogo terminou, revela navios inimigos
                if service.is_finished() {
                    renderer.draw_board_ships(&player2.board, 580, 100, tile_size, &self.asset_manager);
                }

                // Desenha botões de habilidades especiais
                let (radar_uses, bomb_uses) = if service.game.player_one.id == player1.id {
                    (service.game.radar_p1.uses_remaining(), service.game.bombardment_p1.uses_remaining())
                } else {
                    (service.game.radar_p2.uses_remaining(), service.game.bombardment_p2.uses_remaining())
                };

                let h_norm = check_btn_hover(self.mouse_x, self.mouse_y, 580, 440, 100, 32);
                draw_hud_button(renderer, 580, 440, 100, 32, "Normal", h_norm, self.active_skill == ActiveSkill::Normal);

                let h_rad = check_btn_hover(self.mouse_x, self.mouse_y, 690, 440, 120, 32);
                let rad_text = format!("Radar ({})", radar_uses);
                draw_hud_button(renderer, 690, 440, 120, 32, &rad_text, h_rad, self.active_skill == ActiveSkill::Radar);

                let h_bomb = check_btn_hover(self.mouse_x, self.mouse_y, 820, 440, 120, 32);
                let bomb_text = format!("Bomba ({})", bomb_uses);
                draw_hud_button(renderer, 820, 440, 120, 32, &bomb_text, h_bomb, self.active_skill == ActiveSkill::Bombardment);

                // Desenha o highlight / preview de mira
                if service.game.current_player().id == player1.id {
                    let layout = BoardLayout::new(580.0, 100.0, tile_size as u32);
                    let screen_pos = ScreenPosition { x: self.mouse_x as f32, y: self.mouse_y as f32 };
                    let camera = Camera::default();
                    if let Some(coord) = layout.screen_to_cell(screen_pos, &camera) {
                        if coord.col() < self.board_size && coord.row() < self.board_size {
                            match self.active_skill {
                                ActiveSkill::Normal => {
                                    let px = 580 + coord.col() as i32 * tile_size;
                                    let py = 100 + coord.row() as i32 * tile_size;
                                    renderer.fill_rect(px, py, tile_size, tile_size, [255, 255, 255, 100]);
                                }
                                ActiveSkill::Radar => {
                                    // Highlight 3x3
                                    for r in -1..=1 {
                                        for c in -1..=1 {
                                            let col = coord.col() as i32 + c;
                                            let row = coord.row() as i32 + r;
                                            if col >= 0 && col < self.board_size as i32 && row >= 0 && row < self.board_size as i32 {
                                                let px = 580 + col * tile_size;
                                                let py = 100 + row * tile_size;
                                                renderer.fill_rect(px, py, tile_size, tile_size, [255, 255, 0, 80]);
                                            }
                                        }
                                    }
                                }
                                ActiveSkill::Bombardment => {
                                    // Highlight cruz: centro + vizinhos ortogonais
                                    let cells = [
                                        (0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)
                                    ];
                                    for (c, r) in &cells {
                                        let col = coord.col() as i32 + c;
                                        let row = coord.row() as i32 + r;
                                        if col >= 0 && col < self.board_size as i32 && row >= 0 && row < self.board_size as i32 {
                                            let px = 580 + col * tile_size;
                                            let py = 100 + row * tile_size;
                                            renderer.fill_rect(px, py, tile_size, tile_size, [255, 0, 0, 90]);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Desenha Logs
                self.draw_logs_panel(renderer, 60, 490, 840, 90);
            }
            Scene::Finished => {
                renderer.draw_text("PARTIDA CONCLUÍDA!", 340, 150, [255, 215, 0, 255], 2);
                
                renderer.draw_text(&format!("VENCEDOR: {}", self.winner_name), 360, 220, [150, 255, 150, 255], 1);
                
                let hovered_back = check_btn_hover(self.mouse_x, self.mouse_y, 380, 360, 200, 36);
                draw_hud_button(renderer, 380, 360, 200, 36, "Voltar ao Menu", hovered_back, false);
            }
        }
    }

    fn draw_logs_panel(&self, renderer: &mut PixelsRenderer, x: i32, y: i32, w: i32, h: i32) {
        renderer.fill_rect(x, y, w, h, [15, 20, 30, 255]);
        renderer.draw_rect(x, y, w, h, [45, 60, 80, 255]);
        
        renderer.draw_text("RELATÓRIO TÁTICO:", x + 10, y + 8, [150, 180, 210, 255], 1);
        
        let mut draw_y = y + 26;
        let max_items = 3;
        let start = self.logs.len().saturating_sub(max_items);
        for item in &self.logs[start..] {
            renderer.draw_text(&format!("> {}", item), x + 15, draw_y, [220, 220, 220, 255], 1);
            draw_y += 18;
        }
    }
}

impl ApplicationHandler for GraphicalApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = Arc::new(event_loop.create_window(
                Window::default_attributes()
                    .with_title("⚓ Batalha Naval Pixel Art ⚓")
                    .with_inner_size(winit::dpi::LogicalSize::new(960, 600))
            ).unwrap());
            
            let renderer = PixelsRenderer::new(&window, 960, 600).unwrap();
            
            // Injeta o asset manager carregado
            let mut renderer = renderer;
            renderer.asset_manager = Some(Arc::clone(&self.asset_manager));
            
            self.window = Some(window);
            self.renderer = Some(renderer);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    self.mouse_x = (position.x / size.width as f64) * 960.0;
                    self.mouse_y = (position.y / size.height as f64) * 600.0;
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == winit::event::ElementState::Pressed;
                if button == winit::event::MouseButton::Left {
                    self.left_clicked = pressed;
                } else if button == winit::event::MouseButton::Right {
                    self.right_clicked = pressed;
                }
            }
            WindowEvent::KeyboardInput { event: kb_event, .. } => {
                if kb_event.state == winit::event::ElementState::Pressed {
                    match kb_event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => {
                            event_loop.exit();
                        }
                        PhysicalKey::Code(KeyCode::KeyR) => {
                            self.r_pressed = true;
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(mut renderer) = self.renderer.take() {
                    self.update();
                    self.draw(&mut renderer);
                    renderer.present();
                    self.renderer = Some(renderer);
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn draw_hud_button(
    renderer: &mut PixelsRenderer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    is_hovered: bool,
    is_active: bool,
) {
    let bg_color = if is_active {
        [40, 100, 160, 255]
    } else if is_hovered {
        [30, 60, 100, 255]
    } else {
        [15, 30, 50, 255]
    };
    let border_color = if is_active {
        [100, 200, 255, 255]
    } else if is_hovered {
        [70, 140, 200, 255]
    } else {
        [35, 70, 100, 255]
    };
    
    renderer.fill_rect(x, y, w, h, bg_color);
    renderer.draw_rect(x, y, w, h, border_color);
    
    // Desenha texto centralizado
    let text_len = text.len() as i32;
    let char_w = 8;
    let text_w = text_len * char_w;
    let tx = x + (w - text_w) / 2;
    let ty = y + (h - 8) / 2;
    renderer.draw_text(text, tx, ty, [255, 255, 255, 255], 1);
}
