//! Módulo de entrada (Input) — porta de entrada e implementação para o stdin.
//!
//! O trait `InputSource` abstrai a entrada via teclado/mouse.
//! As camadas de domínio e aplicação nunca dependem deste módulo.

use crate::domain::coordinate::Coordinate;

/// Um evento de entrada originado do jogador.
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// O jogador selecionou uma coordenada no tabuleiro.
    CoordinateSelected(Coordinate),
    /// O jogador pressionou uma tecla.
    KeyPressed(Key),
    /// O jogador fechou a janela / solicitou a saída.
    Quit,
}

/// Teclas lógicas (independentes de hardware).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Enter,
    Escape,
    Space,
    R,      // Rotacionar navio
    Char(char),
}

/// Trait implementado por qualquer provedor de entrada (winit, stdin, mock para testes).
pub trait InputSource: Send {
    /// Faz o polling do próximo evento de entrada. Retorna `None` se nenhum estiver disponível.
    fn poll(&mut self) -> Option<InputEvent>;
}

/// Entrada baseada no Stdin para jogo via terminal.
///
/// Trata linhas do tipo `"A5"` ou `"a5"` e as converte em coordenadas.
pub struct StdinInput;

impl InputSource for StdinInput {
    fn poll(&mut self) -> Option<InputEvent> {
        use std::io::{self, BufRead};
        let stdin = io::stdin();
        let line = stdin.lock().lines().next()?.ok()?;
        let line = line.trim();

        if line.eq_ignore_ascii_case("q") || line.eq_ignore_ascii_case("quit") {
            return Some(InputEvent::Quit);
        }

        // Trata ex: "A5" → coluna=0, linha=4
        let mut chars = line.chars();
        let col_char = chars.next()?.to_ascii_uppercase();
        let row_str: String = chars.collect();
        let col = (col_char as u8).checked_sub(b'A')?;
        let row: u8 = row_str.trim().parse::<u8>().ok()?.checked_sub(1)?;
        Coordinate::new(col, row)
            .ok()
            .map(InputEvent::CoordinateSelected)
    }
}

/// Um stub de teste que reproduz uma sequência pré-definida de eventos.
pub struct ScriptedInput {
    events: std::collections::VecDeque<InputEvent>,
}

impl ScriptedInput {
    pub fn new(events: Vec<InputEvent>) -> Self {
        Self { events: events.into() }
    }
}

impl InputSource for ScriptedInput {
    fn poll(&mut self) -> Option<InputEvent> {
        self.events.pop_front()
    }
}
