//! Objetos de valor de Ataque (Attack).
//!
//! `Attack` representa uma única tentativa de tiro. `AttackResult` é o
//! resultado, usado tanto dentro do domínio quanto nas mensagens do protocolo de rede.

use crate::domain::{coordinate::Coordinate, ship::ShipKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Os resultados possíveis de um único tiro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackResult {
    /// O tiro atingiu a água.
    Miss,
    /// O tiro atingiu uma célula de navio.
    Hit,
    /// O tiro atingiu a última célula de um navio, afundando-o.
    Sunk(ShipKind),
}

impl AttackResult {
    pub fn is_hit(&self) -> bool {
        matches!(self, AttackResult::Hit | AttackResult::Sunk(_))
    }

    pub fn is_miss(&self) -> bool {
        *self == AttackResult::Miss
    }

    pub fn is_sunk(&self) -> bool {
        matches!(self, AttackResult::Sunk(_))
    }
}

impl std::fmt::Display for AttackResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AttackResult::Miss        => write!(f, "ÁGUA"),
            AttackResult::Hit         => write!(f, "ACERTO"),
            AttackResult::Sunk(kind)  => write!(f, "AFUNDOU({})", kind.name()),
        }
    }
}

/// Uma única ação de ataque durante um turno.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attack {
    pub id: Uuid,
    pub attacker_id: Uuid,
    pub target_id: Uuid,
    pub coordinate: Coordinate,
    pub result: Option<AttackResult>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Attack {
    pub fn new(attacker_id: Uuid, target_id: Uuid, coordinate: Coordinate) -> Self {
        Self {
            id: Uuid::new_v4(),
            attacker_id,
            target_id,
            coordinate,
            result: None,
            timestamp: chrono::Utc::now(),
        }
    }

    pub fn resolve(&mut self, result: AttackResult) {
        self.result = Some(result);
    }

    pub fn is_resolved(&self) -> bool {
        self.result.is_some()
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miss_is_not_hit() {
        assert!(!AttackResult::Miss.is_hit());
        assert!(AttackResult::Miss.is_miss());
    }

    #[test]
    fn hit_is_hit() {
        assert!(AttackResult::Hit.is_hit());
        assert!(!AttackResult::Hit.is_miss());
    }

    #[test]
    fn sunk_is_hit_and_sunk() {
        let r = AttackResult::Sunk(ShipKind::Destroyer);
        assert!(r.is_hit());
        assert!(r.is_sunk());
        assert!(!r.is_miss());
    }

    #[test]
    fn attack_starts_unresolved() {
        let a = Attack::new(Uuid::new_v4(), Uuid::new_v4(), Coordinate::new_unchecked(3, 4));
        assert!(!a.is_resolved());
    }

    #[test]
    fn resolved_attack_has_result() {
        let mut a = Attack::new(Uuid::new_v4(), Uuid::new_v4(), Coordinate::new_unchecked(3, 4));
        a.resolve(AttackResult::Hit);
        assert!(a.is_resolved());
        assert_eq!(a.result.unwrap(), AttackResult::Hit);
    }
}
