//! Módulo de logging — contexto de log estruturado por módulo.
//!
//! Envolve o crate `log` com macros utilitárias que prefixam uma tag de módulo.
//! Cada subsistema (IA, Rede, Persistência, etc.) usa sua própria tag para que
//! as linhas de log sejam imediatamente atribuíveis a um módulo sem precisar de grep.
//!
//! # Uso
//! ```ignore
//! use crate::logging::{log_info, log_debug, log_warn, log_error};
//! log_info!("IA", "IA Killer escolheu a coordenada {:?}", coord);
//! ```
//!
//! # Inicialização
//! Chame `init()` uma vez na inicialização (em `main.rs`) antes de qualquer chamada de log.

/// Inicializa o logger global a partir da variável de ambiente `RUST_LOG`.
/// Caso não esteja configurada, usa o nível `info` como padrão.
pub fn init() {
    let env = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());
    env_logger::Builder::new()
        .parse_filters(&env)
        .format_timestamp_millis()
        .init();
    log::info!("[Logging] Logger inicializado (nível: {})", env);
}

// ── Macros de log por módulo ───────────────────────────────────────────────────

/// Registra log no nível INFO com uma tag de módulo.
#[macro_export]
macro_rules! log_info {
    ($tag:expr, $($arg:tt)*) => {
        log::info!(concat!("[", $tag, "] "), $($arg)*);
    };
}

/// Registra log no nível DEBUG com uma tag de módulo.
#[macro_export]
macro_rules! log_debug {
    ($tag:expr, $($arg:tt)*) => {
        log::debug!(concat!("[", $tag, "] "), $($arg)*);
    };
}

/// Registra log no nível WARN com uma tag de módulo.
#[macro_export]
macro_rules! log_warn {
    ($tag:expr, $($arg:tt)*) => {
        log::warn!(concat!("[", $tag, "] "), $($arg)*);
    };
}

/// Registra log no nível ERROR com uma tag de módulo.
#[macro_export]
macro_rules! log_error {
    ($tag:expr, $($arg:tt)*) => {
        log::error!(concat!("[", $tag, "] "), $($arg)*);
    };
}
