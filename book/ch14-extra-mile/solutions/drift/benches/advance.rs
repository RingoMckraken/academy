//! How long one tick takes, by fleet size.
//!
//! The `advance` group is **unchanged from Chapter 12**, on purpose: a
//! baseline only means something if the benchmark stays the same while
//! the code changes. Chapter 13 adds a second group, `advance_scarcity`,
//! with the pricing model the game actually plays with.
//!
//! ```sh
//! cargo bench -p drift-ref-ch14 -- --baseline ch12       # compare with Chapter 12
//! cargo bench -p drift-ref-ch14 -- --save-baseline ch13  # remember this one
//! ```
//!
//! Criterion runs each benchmark many times, discards outliers, and
//! reports a confidence interval, then compares with the previous run.
//! HTML reports land in `target/criterion/`.

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use drift_ref_ch14::domain::{ScarcityPricing, ShipId, SystemId, World};
use drift_ref_ch14::scenario::generate;

/// A generated galaxy with every ship on its way somewhere, so a tick has
/// real work to do: hops to count down and routes to continue.
fn busy_world(systems: usize, ships: usize) -> World {
    let mut world = generate(1, systems, ships);
    for i in 0..ships {
        let to = SystemId((i * 7 % systems) as u32 + 1);
        // Some ships are already there; that's fine.
        let _ = world.travel(ShipId(i as u32 + 1), to);
    }
    world
}

fn advance(c: &mut Criterion) {
    let mut group = c.benchmark_group("advance");
    for ships in [10, 100, 1_000, 10_000] {
        let world = busy_world(200, ships);
        group.bench_with_input(BenchmarkId::from_parameter(ships), &world, |b, world| {
            // `iter_batched` runs the setup (a fresh clone) outside the
            // timing, so only `advance` is measured. Returning the world
            // makes criterion drop it outside the timing too.
            b.iter_batched(
                || world.clone(),
                |mut world| {
                    world.advance();
                    world
                },
                BatchSize::LargeInput,
            );
        });
    }
    group.finish();
}

/// The same worlds with scarcity pricing, as in the game. Each quote does
/// floating-point work, so the price pass costs more than with fixed
/// prices, and the market layout matters less in relative terms.
fn advance_scarcity(c: &mut Criterion) {
    let mut group = c.benchmark_group("advance_scarcity");
    for ships in [10, 10_000] {
        let mut world = busy_world(200, ships);
        world.set_pricing(ScarcityPricing::default());
        group.bench_with_input(BenchmarkId::from_parameter(ships), &world, |b, world| {
            b.iter_batched(
                || world.clone(),
                |mut world| {
                    world.advance();
                    world
                },
                BatchSize::LargeInput,
            );
        });
    }
    group.finish();
}

/// Generating is a cost too: every property test and benchmark pays it.
fn generate_galaxy(c: &mut Criterion) {
    c.bench_function("generate 200 systems, 1000 ships", |b| {
        b.iter(|| generate(black_box(1), 200, 1_000));
    });
}

criterion_group!(benches, advance, advance_scarcity, generate_galaxy);
criterion_main!(benches);
