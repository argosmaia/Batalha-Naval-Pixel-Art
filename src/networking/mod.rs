//! Módulo de rede — protocolo de batalha P2P sobre TCP.
//!
//! # Arquitetura
//! Cada jogador executa seu próprio estado de jogo. Os jogadores trocam apenas eventos —
//! o tabuleiro **nunca** é transmitido. Isso evita trapaças e minimiza o uso de banda.
//!
//! # Protocolo
//! Todas as mensagens são codificadas em JSON e terminadas por um caractere de quebra de linha (newline).
//!
//! # Modos suportados
//! - 1v1 (host + convidado/guest)
//! - Modos adicionais (1v2, 2v2) estão estruturados mas ainda não implementados.

pub mod protocol;
pub mod p2p_session;

pub use protocol::{NetMessage, NetResult};
pub use p2p_session::P2pSession;
