//! Mensagens do protocolo de rede P2P.
//!
//! As mensagens são serializadas como linhas JSON (um objeto JSON por linha).
//! Isso mantém o protocolo legível por humanos e fácil de depurar com `netcat`.
//!
//! # Princípio de design
//! Apenas **eventos** são transmitidos — nunca o estado do tabuleiro.
//! Cada jogador mantém seu próprio estado autoritativo e valida
//! os eventos recebidos contra ele.

use serde::{Deserialize, Serialize};
use crate::domain::{attack::AttackResult, ship::ShipKind};

/// Mensagens enviadas de um peer para o outro.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NetMessage {
    /// Pronto para começar — enviado após a conclusão do posicionamento da frota.
    Ready {
        player_name: String,
    },

    /// Declara um tiro na coordenada (coluna, linha).
    Shot {
        col: u8,
        row: u8,
    },

    /// Resposta a um Tiro (Shot) do oponente.
    ShotResult {
        col: u8,
        row: u8,
        result: NetResult,
    },

    /// O jogador remetente se rende.
    Surrender,

    /// Heartbeat / keep-alive.
    Ping,

    /// Resposta ao Ping.
    Pong,

    /// Checagem de sincronização — hash do estado atual do tabuleiro.
    SyncCheck {
        turn: u32,
        hash: u64,
    },
}

/// O resultado de um tiro, enviado de volta pelo jogador defensor.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NetResult {
    Miss,
    Hit,
    Sunk { ship: NetShipKind },
}

/// Tipo de navio transmitido pela rede (espelha o ShipKind do domínio).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NetShipKind {
    Carrier,
    Battleship,
    Cruiser,
    Submarine,
    Destroyer,
}

impl From<ShipKind> for NetShipKind {
    fn from(k: ShipKind) -> Self {
        match k {
            ShipKind::Carrier    => NetShipKind::Carrier,
            ShipKind::Battleship => NetShipKind::Battleship,
            ShipKind::Cruiser    => NetShipKind::Cruiser,
            ShipKind::Submarine  => NetShipKind::Submarine,
            ShipKind::Destroyer  => NetShipKind::Destroyer,
        }
    }
}

impl From<NetShipKind> for ShipKind {
    fn from(k: NetShipKind) -> Self {
        match k {
            NetShipKind::Carrier    => ShipKind::Carrier,
            NetShipKind::Battleship => ShipKind::Battleship,
            NetShipKind::Cruiser    => ShipKind::Cruiser,
            NetShipKind::Submarine  => ShipKind::Submarine,
            NetShipKind::Destroyer  => ShipKind::Destroyer,
        }
    }
}

impl From<AttackResult> for NetResult {
    fn from(r: AttackResult) -> Self {
        match r {
            AttackResult::Miss     => NetResult::Miss,
            AttackResult::Hit      => NetResult::Hit,
            AttackResult::Sunk(k)  => NetResult::Sunk { ship: k.into() },
        }
    }
}

/// Codifica uma mensagem para uma linha JSON (terminada com '\n').
pub fn encode(msg: &NetMessage) -> anyhow::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(msg)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Decodifica uma linha JSON para um NetMessage.
pub fn decode(line: &str) -> anyhow::Result<NetMessage> {
    Ok(serde_json::from_str(line.trim())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_round_trip() {
        let msg = NetMessage::Shot { col: 3, row: 7 };
        let encoded = encode(&msg).unwrap();
        let line = std::str::from_utf8(&encoded).unwrap();
        let decoded = decode(line).unwrap();
        assert_eq!(msg, decoded);
    }

    #[test]
    fn shot_result_serializes_sunk() {
        let msg = NetMessage::ShotResult {
            col: 0,
            row: 0,
            result: NetResult::Sunk { ship: NetShipKind::Destroyer },
        };
        let encoded = encode(&msg).unwrap();
        let decoded = decode(std::str::from_utf8(&encoded).unwrap()).unwrap();
        assert_eq!(msg, decoded);
    }
}
