//! AoS against SoA, by fleet size: `cargo bench -p ch13-drills-solution`.
//!
//! Small fleets fit in cache either way, and the layouts run at about the
//! same speed. Watch what happens as the fleet outgrows the cache.

use ch13_drills_solution::d03_layout::{Fleet, sample_fleet, step_aos};
use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};

fn step(c: &mut Criterion) {
    let mut group = c.benchmark_group("step");
    for ships in [1_000, 10_000, 100_000, 1_000_000] {
        let mut records = sample_fleet(ships);
        let mut fleet = Fleet::from_records(&records);
        // A step with a real `dt` burns fuel, so after enough iterations
        // most ships are empty and later iterations do less work: the
        // measurement drifts. With `dt = 0` every iteration does the same
        // arithmetic on the same data. `black_box` hides the zero from the
        // optimizer, so it can't skip the work.
        group.bench_with_input(BenchmarkId::new("aos", ships), &ships, |b, _| {
            b.iter(|| step_aos(&mut records, black_box(0.0)));
        });
        group.bench_with_input(BenchmarkId::new("soa", ships), &ships, |b, _| {
            b.iter(|| fleet.step(black_box(0.0)));
        });
    }
    group.finish();
}

criterion_group!(benches, step);
criterion_main!(benches);
