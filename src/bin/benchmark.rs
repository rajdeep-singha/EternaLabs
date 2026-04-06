use std::sync::Arc;
use std::thread;
use std::time::Instant;

use bounded_mpmc_queue::{BoundedQueue, MpmcQueue};

fn run_benchmark(cap: usize, p: usize, c: usize) {
    let q = Arc::new(MpmcQueue::new(cap));
    let ops = 100_000;

    let start = Instant::now();

    let mut handles = vec![];

    for _ in 0..p {
        let q = Arc::clone(&q);
        handles.push(thread::spawn(move || {
            for i in 0..ops {
                q.push(i);
            }
        }));
    }

    for _ in 0..c {
        let q = Arc::clone(&q);
        handles.push(thread::spawn(move || {
            for _ in 0..ops {
                q.pop();
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    let elapsed = start.elapsed().as_secs_f64();
    let total = (p + c) * ops;

    println!(
        "Cap={} P={} C={} Throughput={:.2} ops/sec",
        cap,
        p,
        c,
        total as f64 / elapsed
    );
}

fn main() {
    let capacities = [64, 256, 1024];
    let threads = [1, 2, 4, 8, 16];

    for &cap in &capacities {
        for &t in &threads {
            run_benchmark(cap, t, t);
        }

        run_benchmark(cap, 8, 2);
        run_benchmark(cap, 2, 8);
    }
}