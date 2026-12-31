use criterion::{Criterion, criterion_group, criterion_main};
use kmer_core::{count_kmers_naive, count_kmers_packed};
use std::hint::black_box;

fn genome() -> String {
    // a deterministic pseudo-random 200 kb sequence
    let mut x: u64 = 42;
    (0..200_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            b"ACGT"[(x % 4) as usize] as char
        })
        .collect()
}

fn bench(c: &mut Criterion) {
    let seq = genome();
    let mut group = c.benchmark_group("count 11-mers in 200 kb");
    group.bench_function("naive (String keys)", |b| {
        b.iter(|| count_kmers_naive(black_box(&seq), 11))
    });
    group.bench_function("packed (u64 keys)", |b| {
        b.iter(|| count_kmers_packed(black_box(seq.as_bytes()), 11))
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
