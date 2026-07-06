//! Tipos de erro centralizados para toda a aplicação.
//!
//! Cada subsistema define suas variantes aqui para que a propagação de erros
//! seja explícita e bem documentada, sem poluir a base de código com `Box<dyn Error>`.

use thiserror::Error;

/// Erro de nível superior da aplicação.
///
/// Variantes planas (sem enums de erro aninhados) simplificam a propagação entre camadas.
/// Cada camada mapeia seus erros internos para a variante correspondente do `AppError`
/// por meio de `.map_err()`.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Erro de domínio: {0}")]
    DomainError(String),

    #[error("Erro de banco de dados: {0}")]
    Database(String),

    #[error("Registro não encontrado: {0}")]
    NotFound(String),

    #[error("Erro de serialização: {0}")]
    Serialization(String),

    #[error("Erro interno: {0}")]
    Internal(String),

    #[error("Erro de E/S: {0}")]
    Io(String),

    #[error("Estado inválido: {0}")]
    InvalidState(String),

    #[error("Erro de rede: {0}")]
    Network(String),

    #[error("Erro de áudio: {0}")]
    Audio(String),

    #[error("Erro de recurso (asset): {0}")]
    Asset(String),

    #[error("Erro de configuração: {0}")]
    Config(String),
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

/// Erros originados na camada de domínio.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Coordenada inválida: ({0}, {1})")]
    InvalidCoordinate(u8, u8),

    #[error("Célula já atacada em ({0}, {1})")]
    CellAlreadyAttacked(u8, u8),

    #[error("Posicionamento do navio é inválido")]
    InvalidPlacement,

    #[error("Sobreposição de navios detectada")]
    ShipOverlap,

    #[error("A frota já está completa")]
    FleetComplete,

    #[error("Não é o turno do jogador correto")]
    WrongTurn,

    #[error("O jogo já acabou")]
    GameOver,

    #[error("O jogo ainda não começou")]
    GameNotStarted,

    #[error("Habilidade especial não disponível")]
    AbilityUnavailable,
}

/// Alias de conveniência.
pub type Result<T> = std::result::Result<T, AppError>;
