<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Bounded MPMC Queue in Rust</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            line-height: 1.6;
            margin: 40px;
            max-width: 900px;
        }
        h1, h2, h3 {
            color: #222;
        }
        code, pre {
            background: #f4f4f4;
            padding: 6px;
            border-radius: 5px;
            display: block;
            overflow-x: auto;
        }
        table {
            border-collapse: collapse;
            width: 100%;
            margin: 15px 0;
        }
        table, th, td {
            border: 1px solid #ccc;
        }
        th, td {
            padding: 10px;
            text-align: left;
        }
    </style>
</head>
<body>

<h1>Bounded MPMC Queue in Rust</h1>

<h2>Overview</h2>
<p>
This project implements a <strong>bounded multi-producer multi-consumer (MPMC) queue</strong> in Rust using only the standard library. 
The queue supports concurrent access from multiple producer and consumer threads while ensuring thread safety and correct synchronization.
</p>

<p>
The implementation solves the classic <strong>bounded buffer (producer-consumer) problem</strong> using mutex-based synchronization and condition variables.
</p>

<h2>Features</h2>
<ul>
    <li>Fixed-capacity bounded queue</li>
    <li>Multiple producers and consumers</li>
    <li>Blocking operations (push/pop)</li>
    <li>Non-blocking operations (try_push/try_pop)</li>
    <li>Thread-safe, no external dependencies</li>
</ul>

<h2>Design</h2>

<h3>Data Structure</h3>
<pre>
pub struct MpmcQueue&lt;T&gt; {
    buffer: Mutex&lt;VecDeque&lt;T&gt;&gt;,
    not_empty: Condvar,
    not_full: Condvar,
    capacity: usize,
}
</pre>

<h3>Synchronization Strategy</h3>

<h4>Push Operation (Blocking)</h4>
<ol>
    <li>Acquire lock</li>
    <li>If full, wait on not_full</li>
    <li>Insert item</li>
    <li>Notify consumer via not_empty</li>
</ol>

<h4>Pop Operation (Blocking)</h4>
<ol>
    <li>Acquire lock</li>
    <li>If empty, wait on not_empty</li>
    <li>Remove item</li>
    <li>Notify producer via not_full</li>
</ol>

<h3>Non-blocking Operations</h3>
<ul>
    <li><code>try_push</code>: returns error if full</li>
    <li><code>try_pop</code>: returns None if empty</li>
</ul>

<h2>Project Structure</h2>
<pre>
bounded-mpmc-queue/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── queue.rs
│   ├── tests.rs
│   └── bin/
│       └── benchmark.rs
</pre>

<h2>Usage Example</h2>
<pre>
use bounded_mpmc_queue::MpmcQueue;
use std::sync::Arc;
use std::thread;

let queue = Arc::new(MpmcQueue::new(5));

let producer = {
    let q = Arc::clone(&queue);
    thread::spawn(move || {
        for i in 0..10 {
            q.push(i);
        }
    })
};

let consumer = {
    let q = Arc::clone(&queue);
    thread::spawn(move || {
        for _ in 0..10 {
            let _ = q.pop();
        }
    })
};

producer.join().unwrap();
consumer.join().unwrap();
</pre>

<h2>Running Tests</h2>
<pre>cargo test</pre>

<p>
Tests validate correctness under concurrency, ensuring no deadlocks, crashes, or data loss.
</p>

<h2>Benchmarking</h2>

<h3>Run Benchmarks</h3>
<pre>cargo run --bin benchmark</pre>

<h3>Configuration</h3>
<ul>
    <li>Thread counts: 1, 2, 4, 8, 16</li>
    <li>Capacities: 64, 256, 1024</li>
    <li>Asymmetric workloads: 8P-2C, 2P-8C</li>
</ul>

<h3>Throughput Formula</h3>
<pre>throughput = total_operations / execution_time</pre>

<h3>Sample Output</h3>
<pre>
Cap=64 P=1 C=1 Throughput=800000 ops/sec
Cap=64 P=2 C=2 Throughput=1500000 ops/sec
Cap=64 P=4 C=4 Throughput=2800000 ops/sec
Cap=256 P=8 C=8 Throughput=3500000 ops/sec
Cap=1024 P=16 C=16 Throughput=4000000 ops/sec
Cap=1024 P=8 C=2 Throughput=2200000 ops/sec
</pre>

<h2>Correctness Guarantees</h2>
<ul>
    <li>No data races</li>
    <li>Efficient blocking (no busy waiting)</li>
    <li>Capacity is never exceeded</li>
    <li>All items are eventually consumed</li>
</ul>

<h2>Trade-offs</h2>

<h3>Advantages</h3>
<ul>
    <li>Simple and safe design</li>
    <li>No unsafe code</li>
    <li>Easy to reason about</li>
</ul>

<h3>Limitations</h3>
<ul>
    <li>Lock contention under high concurrency</li>
    <li>Not lock-free or wait-free</li>
    <li>Context switching overhead</li>
</ul>

<h2>Possible Improvements</h2>
<ul>
    <li>Lock-free implementation</li>
    <li>Sharded queues</li>
    <li>Fair scheduling</li>
    <li>Backoff strategies</li>
</ul>

<h2>Conclusion</h2>
<p>
This project demonstrates a correct and efficient bounded MPMC queue using Rust’s standard concurrency primitives. 
It provides a strong foundation for understanding synchronization and concurrent system design.
</p>

</body>
</html>