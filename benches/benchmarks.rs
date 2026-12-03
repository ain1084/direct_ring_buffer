use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};
use direct_ring_buffer::create_ring_buffer;
use std::{
    hint::{black_box, spin_loop},
    thread,
};

fn bench_write<T: Copy + Default + 'static>(c: &mut Criterion) {
    const N: usize = 1_000_000;
    let mut g = c.benchmark_group(format!("write_element::<{}>", std::any::type_name::<T>()));
    g.throughput(Throughput::ElementsAndBytes {
        elements: N as u64,
        bytes: (N * size_of::<T>()) as u64,
    });

    g.bench_function("cold_empty_buffer", |b| {
        b.iter_batched(
            || create_ring_buffer::<T>(N),
            |(mut p, _c)| {
                for _ in 0..N {
                    let ok = p.write_element(T::default());
                    debug_assert!(ok);
                }
            },
            BatchSize::LargeInput,
        );
    });

    g.finish();
}

fn bench_read<T: Copy + Default + 'static>(c: &mut Criterion) {
    const N: usize = 1_000_000;
    let mut g = c.benchmark_group(format!("read_element::<{}>", std::any::type_name::<T>()));
    g.throughput(Throughput::ElementsAndBytes {
        elements: N as u64,
        bytes: (N * size_of::<T>()) as u64,
    });

    g.bench_function("full_buffer", |b| {
        b.iter_batched(
            || {
                let (mut p, c) = create_ring_buffer::<T>(N);
                for _ in 0..N {
                    let _ = p.write_element(T::default());
                }
                c
            },
            |mut c| {
                for _ in 0..N {
                    black_box(c.read_element().unwrap());
                }
            },
            BatchSize::LargeInput,
        );
    });

    g.finish();
}

fn bench_elements<T: Copy + Default + 'static>(c: &mut Criterion) {
    bench_write::<T>(c);
    bench_read::<T>(c);
}

fn bench_cross_thread_transfer(c: &mut Criterion) {
    const N: usize = 1_000_000;
    const CAPACITY: usize = 4096;
    let mut group = c.benchmark_group("cross_thread_transfer::<usize>");
    group.throughput(Throughput::ElementsAndBytes {
        elements: N as u64,
        bytes: (N * size_of::<usize>()) as u64,
    });

    group.bench_function("elements", |b| {
        b.iter_batched(
            || create_ring_buffer::<usize>(CAPACITY),
            |(mut producer, mut consumer)| {
                let writer = thread::spawn(move || {
                    for value in 0..N {
                        while !producer.write_element(value) {
                            spin_loop();
                        }
                    }
                });

                for _ in 0..N {
                    loop {
                        if let Some(value) = consumer.read_element() {
                            black_box(value);
                            break;
                        }
                        spin_loop();
                    }
                }
                writer.join().expect("producer thread panicked");
            },
            BatchSize::LargeInput,
        );
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_elements::<u8>,
    bench_elements::<u16>,
    bench_elements::<u32>,
    bench_elements::<usize>,
    bench_cross_thread_transfer
);
criterion_main!(benches);
