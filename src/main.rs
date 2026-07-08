//! Ponto de entrada (Entry point) — Batalha Naval.
//!
//! Inicializa todos os subsistemas e executa o loop de jogo.
//! Pode rodar em modo terminal (com a flag --terminal / -t) ou gráfico (padrão).

mod ai;
mod animation;
mod application;
mod assets;
mod audio;
mod config;
mod core;
mod domain;
mod input;
mod logging;
mod networking;
mod persistence;
mod renderer;
mod ui;
mod utils;

use std::sync::Arc;
use std::io::{self, BufRead, Write};

use application::{game_service::{GameService, NullNotifier}, ports::GameRepository};
use domain::player::AiLevel;
use input::{InputEvent, InputSource, StdinInput};
use persistence::{JsonHeatMapRepository, SqliteGameRepository};
use ui::{TerminalUi, Ui};
use utils::random::Rng;
use assets::AssetManager;

fn main() -> anyhow::Result<()> {
    // ── 1. Logs / Logging ──────────────────────────────────────────────────────
    logging::init();

    // ── 2. Configurações / Config ──────────────────────────────────────────────
    let settings = config::load();
    log::info!("[Main] Configurações: target_fps={}, ai={}", settings.target_fps, settings.default_ai_level);

    // ── 3. Persistência / Persistence ──────────────────────────────────────────
    let conn = persistence::open_db(&settings.db_path)?;
    let game_repo: Arc<dyn GameRepository> =
        Arc::new(SqliteGameRepository::new(conn));
    let _heat_map_repo = JsonHeatMapRepository::new(&settings.saves_dir);

    // Verifica argumentos da linha de comando
    let args: Vec<String> = std::env::args().collect();
    let use_terminal = args.iter().any(|arg| arg == "--terminal" || arg == "-t");

    if use_terminal {
        run_terminal_mode(game_repo)?;
    } else {
        run_graphical_mode(game_repo)?;
    }

    Ok(())
}

fn run_graphical_mode(game_repo: Arc<dyn GameRepository>) -> anyhow::Result<()> {
    log::info!("[Main] Iniciando modo gráfico...");
    
    // Carrega assets
    let mut asset_manager = AssetManager::new();
    let assets_path = std::path::Path::new("assets/animations");
    if let Err(e) = asset_manager.load_all_assets(assets_path) {
        log::error!("[Main] Falha ao carregar assets: {:?}", e);
    }
    
    let event_loop = winit::event_loop::EventLoop::new()?;
    let mut app = ui::graphical::GraphicalApp::new(Arc::new(asset_manager), game_repo);
    event_loop.run_app(&mut app)?;
    
    Ok(())
}

fn run_terminal_mode(game_repo: Arc<dyn GameRepository>) -> anyhow::Result<()> {
    log::info!("[Main] Iniciando modo terminal...");
    // ── 4. Notificador (terminal) / Notifier ───────────────────────────────────
    let notifier = Arc::new(NullNotifier);

    // ── 5. Tela de Boas-Vindas ─────────────────────────────────────────────────
    println!("\n╔══════════════════════════════════════╗");
    println!("║       ⚓  BATALHA NAVAL  ⚓            ║");
    println!("╚══════════════════════════════════════╝\n");

    // ── 6. Configuração do Jogo / Game setup ────────────────────────────────────
    println!("Seu nome: ");
    let player_name = read_line()?.trim().to_string();
    let player_name = if player_name.is_empty() { "Jogador".to_string() } else { player_name };

    println!("\nEscolha a dificuldade da IA:");
    println!("  1. Noob");
    println!("  2. Jogador");
    println!("  3. Assassino");
    println!("  4. Destruidor");
    println!("  5. A Experiência");
    print!("Opção [1-5]: ");
    io::stdout().flush()?;
    let ai_level = match read_line()?.trim() {
        "1" => AiLevel::Noob,
        "2" => AiLevel::Player,
        "3" => AiLevel::Killer,
        "4" => AiLevel::Destroyer,
        "5" => AiLevel::TheExperience,
        _   => AiLevel::Player,
    };
    println!("IA escolhida: {}", ai_level);

    // ── 7. Criação do serviço de jogo / Game service ───────────────────────────
    let mut service = GameService::new_vs_ai(
        &player_name,
        ai_level,
        Arc::clone(&game_repo),
        notifier,
    )?;

    let mut rng = Rng::new();
    let mut ui = TerminalUi;

    // ── 8. Fase de Posicionamento / Placement ──────────────────────────────────
    println!("\n── FASE DE POSICIONAMENTO ──");
    println!("Posicionando seus navios aleatoriamente... (posicionamento manual em breve)");

    let player_id = service.game.player_one.id;
    let ai_id = service.game.player_two.id;

    // Posicionamento automático para ambos os jogadores (a interface de posicionamento manual virá na fase gráfica).
    service.auto_place(player_id, &mut rng)?;
    service.auto_place(ai_id, &mut rng)?;

    // ── 9. Início da Batalha / Start battle ────────────────────────────────────
    service.start_battle()?;
    println!("⚓ Batalha começou! Seus navios foram posicionados.");
    println!("Comandos: Digite uma coordenada como 'A1' ou 'j9' para atacar. 'q' para sair.\n");

    // ── 10. Loop de Batalha / Battle loop ──────────────────────────────────────
    let mut input = StdinInput;

    loop {
        // Renderiza o estado atual.
        ui.render(&service.game);

        if service.is_finished() {
            let winner = service.winner_id().unwrap();
            if winner == player_id {
                ui.show_message("🎉 Você venceu! Parabéns!");
            } else {
                ui.show_message("💀 Você perdeu. Tente novamente!");
            }
            break;
        }

        // Determina de quem é a vez.
        let current_is_human = service.game.current_player().id == player_id;

        if current_is_human {
            print!("Seu turno — coordenada: ");
            io::stdout().flush()?;

            match input.poll() {
                Some(InputEvent::Quit) => {
                    println!("Saindo...");
                    break;
                }
                Some(InputEvent::CoordinateSelected(coord)) => {
                    match service.human_attack(coord) {
                        Ok(result) => {
                            println!("Resultado: {}", result);
                        }
                        Err(e) => {
                            println!("[!] Erro: {}. Tente novamente.", e);
                        }
                    }
                }
                _ => {
                    println!("[!] Entrada inválida. Use formato 'A1' a 'J10'.");
                }
            }
        } else {
            // Turno da IA.
            match service.ai_turn()? {
                Some((coord, result)) => {
                    println!(
                        "IA ataca {}{} → {}",
                        (b'A' + coord.col()) as char,
                        coord.row() + 1,
                        result
                    );
                }
                None => {
                    log::warn!("[Main] Turno da IA retornou None — nenhuma IA configurada?");
                }
            }
        }
    }

    log::info!("[Main] Sessão de jogo encerrada");
    Ok(())
}

fn read_line() -> io::Result<String> {
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line)
}
