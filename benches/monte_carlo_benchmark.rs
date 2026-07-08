use criterion::{black_box, criterion_group, criterion_main, Criterion};
use battle_naval::{
    ai::monte_carlo,
    ai::traits::BoardSnapshot,
    domain::ship::ShipKind,
};

fn monte_carlo_benchmark(c: &mut Criterion) {
    c.bench_function("monte_carlo::run (5000 simulations, full fleet)", |b| {
        let snapshot = BoardSnapshot::new(10, vec![
            ShipKind::Carrier,
            ShipKind::Battleship,
            ShipKind::Cruiser,
            ShipKind::Submarine,
            ShipKind::Destroyer,
        ]);
        b.iter(|| {
            let _ = black_box(monte_carlo::run(&snapshot, 5_000));
        });
    });
}

criterion_group!(benches, monte_carlo_benchmark);
criterion_main!(benches);
