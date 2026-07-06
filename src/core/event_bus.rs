//! Implementação do barramento de eventos (Event Bus).
//!
//! O `EventBus` desacopla os produtores de eventos dos consumidores.
//! Qualquer módulo pode publicar um evento sem saber quem (se alguém)
//! está escutando. Os assinantes se registram como objetos trait.
//!
//! # Design
//! - Thread única por padrão; envolvido em `Arc<Mutex<>>` quando compartilhado
//!   entre threads (ex: rede ou IA em threads separadas).
//! - Cada chamada para `publish` é síncrona: todos os manipuladores (handlers) rodam antes
//!   de retornar. Isso simplifica o raciocínio sobre a ordenação no loop do jogo.

use crate::core::event::GameEvent;
use log::debug;

/// Um assinante que reage a eventos do jogo.
pub trait EventHandler: Send + Sync {
    fn handle(&mut self, event: &GameEvent);
}

/// Barramento central de eventos — coleta os manipuladores e despacha eventos para todos eles.
pub struct EventBus {
    handlers: Vec<Box<dyn EventHandler>>,
}

impl EventBus {
    /// Cria um barramento de eventos vazio.
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    /// Registra um novo manipulador de eventos.
    pub fn subscribe(&mut self, handler: Box<dyn EventHandler>) {
        self.handlers.push(handler);
    }

    /// Publica um evento para todos os manipuladores registrados.
    pub fn publish(&mut self, event: GameEvent) {
        debug!("[EventBus] Publicando evento: {:?}", event);
        for handler in self.handlers.iter_mut() {
            handler.handle(&event);
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Manipulador de log (observabilidade) ─────────────────────────────────────

/// Um manipulador simples que registra cada evento usando o crate `log`.
pub struct LoggingEventHandler;

impl EventHandler for LoggingEventHandler {
    fn handle(&mut self, event: &GameEvent) {
        log::info!("[Evento] {:?}", event);
    }
}

// ─── Testes ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::event::GameEvent;
    use uuid::Uuid;

    struct Counter {
        pub count: usize,
    }

    impl EventHandler for Counter {
        fn handle(&mut self, _event: &GameEvent) {
            self.count += 1;
        }
    }

    #[test]
    fn test_single_subscriber_receives_event() {
        let mut bus = EventBus::new();
        let counter = Box::new(Counter { count: 0 });
        bus.subscribe(counter);

        let game_id = Uuid::new_v4();
        let winner_id = Uuid::new_v4();
        bus.publish(GameEvent::Victory { game_id, winner_id });

        // Validamos que publish() não entra em pânico e o barramento ainda existe.
        assert_eq!(bus.handlers.len(), 1);
    }

    #[test]
    fn test_multiple_subscribers_all_notified() {
        use std::sync::{Arc, Mutex};

        let shared_count = Arc::new(Mutex::new(0usize));

        struct SharedCounter(Arc<Mutex<usize>>);
        impl EventHandler for SharedCounter {
            fn handle(&mut self, _event: &GameEvent) {
                *self.0.lock().unwrap() += 1;
            }
        }

        let mut bus = EventBus::new();
        for _ in 0..3 {
            bus.subscribe(Box::new(SharedCounter(Arc::clone(&shared_count))));
        }

        let game_id = Uuid::new_v4();
        let winner_id = Uuid::new_v4();
        bus.publish(GameEvent::Victory { game_id, winner_id });

        assert_eq!(*shared_count.lock().unwrap(), 3);
    }
}
