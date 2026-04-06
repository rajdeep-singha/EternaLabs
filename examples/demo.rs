use bounded_mpmc_queue::{BoundedQueue, MpmcQueue};
use std::sync::Arc;
use std::thread;

fn main() {
    let q = Arc::new(MpmcQueue::new(5));

    let producer = {
        let q = Arc::clone(&q);
        thread::spawn(move || {
            for i in 0..10 {
                q.push(i);
                println!("Produced {}", i);
            }
        })
    };

    let consumer = {
        let q = Arc::clone(&q);
        thread::spawn(move || {
            for _ in 0..10 {
                let val = q.pop();
                println!("Consumed {}", val);
            }
        })
    };

    producer.join().unwrap();
    consumer.join().unwrap();
}