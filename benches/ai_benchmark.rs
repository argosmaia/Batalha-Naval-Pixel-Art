use criterion::{black_box, criterion_group, criterion_main, Criterion};
use battle_naval::{
    ai::{killer::KillerAi, traits::{AiStrategy, BoardSnapshot}},
    domain::{coordinate::Coordinate, ship::ShipKind, attack::AttackResult},
};

fn killer_ai_benchmark(c: &mut Criterion) {
    c.bench_function("KillerAi::choose_attack (5000 sims)", |b| {
        let mut ai = KillerAi::new(5_000);
        let snapshot = BoardSnapshot::new(10, vec![
            ShipKind::Carrier,
            ShipKind::Battleship,
            ShipKind::Cruiser,
            ShipKind::Submarine,
            ShipKind::Destroyer,
        ]);
        b.iter(|| {
            let _coord = black_box(ai.choose_attack(&snapshot));
        });
    });
}

criterion_group!(benches, killer_ai_benchmark);
criterion_main!(benches);
