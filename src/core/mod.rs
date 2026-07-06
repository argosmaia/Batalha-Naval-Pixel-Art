//! Módulo core: erros, eventos e barramento de eventos compartilhados.
//!
//! Este módulo tem zero dependências de gráficos, áudio ou rede.
//! Ele forma o anel mais interno da Arquitetura Limpa (Clean Architecture).

pub mod error;
pub mod event;
pub mod event_bus;
