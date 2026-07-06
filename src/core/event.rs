//! Eventos de domínio.
//!
//! Eventos são dados puros — eles não carregam comportamento e não dependem de nada
//! fora do modelo de domínio (sem gráficos, sem E/S).
//!
//! Os assinantes recebem eventos clonados; o barramento de eventos é o único
//! canal de comunicação entre módulos que, de outra forma, não se conhecem.

use crate::domain::{
    attack::AttackResult,
    coordinate::Coordinate,
    ship::ShipKind,
};
use uuid::Uuid;

/// Todos os eventos possíveis emitidos durante uma sessão de jogo.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    /// Um navio foi posicionado com sucesso em um tabuleiro.
    ShipPlaced {
        game_id: Uuid,
        player_id: Uuid,
        ship_kind: ShipKind,
        positions: Vec<Coordinate>,
    },

    /// Um tiro foi disparado na coordenada especificada.
    ShotFired {
        game_id: Uuid,
        attacker_id: Uuid,
        target_id: Uuid,
        coordinate: Coordinate,
    },

    /// Um tiro resultou em um acerto.
    Hit {
        game_id: Uuid,
        attacker_id: Uuid,
        target_id: Uuid,
        coordinate: Coordinate,
        result: AttackResult,
    },

    /// Um tiro errou a mira (água).
    Miss {
        game_id: Uuid,
        attacker_id: Uuid,
        target_id: Uuid,
        coordinate: Coordinate,
    },

    /// Um navio foi afundado por completo.
    ShipSunk {
        game_id: Uuid,
        player_id: Uuid,
        ship_kind: ShipKind,
    },

    /// O jogo foi ganho por alguém.
    Victory {
        game_id: Uuid,
        winner_id: Uuid,
    },

    /// O jogo foi perdido (do ponto de vista de um jogador).
    Defeat {
        game_id: Uuid,
        loser_id: Uuid,
    },

    /// Um escaneamento de radar foi utilizado.
    RadarUsed {
        game_id: Uuid,
        player_id: Uuid,
        center: Coordinate,
        /// Coordenadas que revelaram a presença de um navio (não posições exatas).
        revealed: Vec<Coordinate>,
    },

    /// Um bombardeio (ataque em área) foi utilizado.
    BombardmentUsed {
        game_id: Uuid,
        player_id: Uuid,
        center: Coordinate,
        affected: Vec<(Coordinate, AttackResult)>,
    },

    /// A fase do jogo mudou (posicionamento → jogando → finalizado).
    PhaseChanged {
        game_id: Uuid,
        new_phase: String,
    },
}
