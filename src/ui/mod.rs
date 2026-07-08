//! Módulo de UI — porta de UI e implementação para terminal.
//!
//! A UI apenas **lê** o estado do jogo — ela nunca o modifica.
//! Qualquer entrada do jogador é encaminhada para o módulo de entrada, sem processamento aqui.

pub mod graphical;

use crate::domain::{
    board::{Board, CellState},
    coordinate::BOARD_SIZE,
    game::Game,
};

/// Porta do sistema de UI.
pub trait Ui: Send {
    /// Renderiza o estado completo do jogo para o meio de saída correspondente.
    fn render(&mut self, game: &Game);
    /// Exibe uma mensagem para o jogador.
    fn show_message(&mut self, msg: &str);
    /// Exibe a tabela de ranking.
    fn show_ranking(&mut self, ranking: &[(String, u32, u32)]);
}

/// UI de Terminal — renderiza arte ASCII para a saída padrão (stdout).
pub struct TerminalUi;

impl Ui for TerminalUi {
    fn render(&mut self, game: &Game) {
        println!("\n═══════════════ BATALHA NAVAL ═══════════════");
        println!("Turno: {}  |  Fase: {}", game.turn_number, game.phase);
        println!("Jogador atual: {}", game.current_player().name);
        println!();

        println!("── {} (você) ──", game.player_one.name);
        print_board(&game.player_one.board, true);
        println!();

        println!("── {} (inimigo) ──", game.player_two.name);
        print_board(&game.player_two.board, false);
        println!();
    }

    fn show_message(&mut self, msg: &str) {
        println!("[!] {}", msg);
    }

    fn show_ranking(&mut self, ranking: &[(String, u32, u32)]) {
        println!("\n══ RANKING ══");
        println!("{:<20} {:>6} {:>6}", "Nome", "Vitórias", "Derrotas");
        for (name, wins, losses) in ranking {
            println!("{:<20} {:>6} {:>6}", name, wins, losses);
        }
    }
}

/// Desenha o tabuleiro na saída padrão (stdout).
/// `show_ships`: se verdadeiro, exibe seus próprios navios; caso contrário, oculta os navios do oponente.
fn print_board(board: &Board, show_ships: bool) {
    let size = BOARD_SIZE as usize;
    print!("   ");
    for c in 0..size {
        print!(" {}", (b'A' + c as u8) as char);
    }
    println!();

    for row in 0..size {
        print!("{:2} ", row + 1);
        for col in 0..size {
            let coord = crate::domain::coordinate::Coordinate::new_unchecked(col as u8, row as u8);
            let cell = board.cell(coord);
            let symbol = match cell {
                CellState::Empty  => if show_ships { '·' } else { '·' },
                CellState::Ship   => if show_ships { '▣' } else { '·' },
                CellState::Missed => '○',
                CellState::Hit    => '✕',
            };
            print!(" {}", symbol);
        }
        println!();
    }
}
