use super::*;
use std::sync::Arc; // Atomic reference counting
use std::thread;

#[test]
fn basic_test() {
    let q = MpmcQueue::new(2);
    q.push(1);
    assert_eq!(q.pop(), 1);
}

#[test]
fn concurrent_test() {
    let q = Arc::new(MpmcQueue::new(100));
    let mut handles = vec![];

    for _ in 0..4 {
        let q = Arc::clone(&q);
        handles.push(thread::spawn(move || {
            for i in 0..1000 {
                q.push(i);
            }
        }));
    }

    for _ in 0..4 {
        let q = Arc::clone(&q);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                q.pop();
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
}