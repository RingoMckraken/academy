//! Linear scan vs binary search, by list size. Run it with
//! `cargo bench -p ch12-drills-solution`.
//!
//! The question isn't "which is faster" but "from what size on". Small
//! lists fit in cache and a scan is branch-predictable; the crossover is
//! usually somewhere in the tens.

use std::hint::black_box;

use ch12_drills_solution::d05_bench::{StationIndex, find_linear, stations};
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};

fn lookup(c: &mut Criterion) {
    let mut group = c.benchmark_group("lookup");
    for size in [4, 16, 64, 256, 4096] {
        let list = stations(size);
        let index = StationIndex::new(&list);
        // Look up the last name in the list: the worst case for the scan,
        // and nothing special for the index.
        let name = list[size - 1].name.clone();
        group.bench_with_input(BenchmarkId::new("linear", size), &size, |b, _| {
            // `black_box` stops the optimizer from computing the answer
            // once, outside the loop, because the inputs never change.
            b.iter(|| find_linear(black_box(&list), black_box(&name)));
        });
        group.bench_with_input(BenchmarkId::new("binary", size), &size, |b, _| {
            b.iter(|| black_box(&index).find(black_box(&name)));
        });
    }
    group.finish();
}

criterion_group!(benches, lookup);
criterion_main!(benches);
