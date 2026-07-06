//! Entidade Turno (Turn).

use crate::domain::{attack::Attack, coordinate::Coordinate};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A ação que um jogador executou em seu turno.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TurnAction {
    NormalAttack(Attack),
    RadarScan { center: Coordinate },
    BombardmentLaunch { center: Coordinate },
}

/// Um único turno no jogo — registra quem agiu e o que fez.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub number: u32,
    pub player_id: Uuid,
    pub action: TurnAction,
}

impl Turn {
    pub fn new(number: u32, player_id: Uuid, action: TurnAction) -> Self {
        Self { number, player_id, action }
    }
}
