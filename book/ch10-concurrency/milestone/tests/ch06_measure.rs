//! Chapter 6: an optional measurement, not an acceptance test.
//!
//! Is a map really better than a Vec for looking systems up by id? Measure
//! it rather than guess. Run in release mode (debug timings mean little):
//!
//!     cargo test --release --test ch06_measure -- --ignored --nocapture
//!
//! Try different sizes. Where does the linear scan stop winning?

use std::hint::black_box;
use std::time::Instant;

use drift::domain::{Coord, Economy, StarSystem, SystemId, World};

#[test]
#[ignore = "a timing experiment: run it by hand with --release --ignored --nocapture"]
fn lookup_by_id_map_vs_vec() {
    for size in [4u32, 16, 64, 256, 1024] {
        let mut world = World::new();
        let mut vec = Vec::new();
        for id in 0..size {
            let system = StarSystem::new(
                SystemId(id),
                format!("S{id}"),
                Coord::new(0, 0),
                Economy::Frontier,
            );
            vec.push(system.clone());
            world.add_system(system);
        }

        let lookups = 200_000u32;
        let start = Instant::now();
        for i in 0..lookups {
            black_box(world.system(SystemId(i % size)));
        }
        let map_time = start.elapsed();

        let start = Instant::now();
        for i in 0..lookups {
            let id = SystemId(i % size);
            black_box(vec.iter().find(|s| s.id == id));
        }
        let vec_time = start.elapsed();

        println!(
            "{size:>5} systems: World::system {:>8.1} ns/lookup, Vec scan {:>8.1} ns/lookup",
            map_time.as_nanos() as f64 / f64::from(lookups),
            vec_time.as_nanos() as f64 / f64::from(lookups),
        );
    }
}
