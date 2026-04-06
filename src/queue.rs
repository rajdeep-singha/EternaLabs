use std::{collections::VecDeque, sync::{Condvar, Mutex}};

use crate::BoundedQueue;

pub struct MpmcQueue<T> {
    buffer: Mutex<VecDeque<T>>,
    not_empty: Condvar,
    not_full: Condvar,
    capacity: usize,
}

impl<T: Send> BoundedQueue<T> for MpmcQueue<T> {
    fn new(capacity: usize) -> Self {
        Self {
            buffer: Mutex::new(VecDeque::with_capacity(capacity)),
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
            capacity,
        }
    }

    fn push(&self, item: T) {
        let mut guard = self.buffer.lock().unwrap();

        while guard.len() == self.capacity {
            guard = self.not_full.wait(guard).unwrap();
        }

        guard.push_back(item);
        self.not_empty.notify_one();
    }

    fn pop(&self) -> T {
        let mut guard = self.buffer.lock().unwrap();

        while guard.is_empty() {
            guard = self.not_empty.wait(guard).unwrap();
        }

        let item = guard.pop_front().unwrap();
        self.not_full.notify_one();
        item
    }

    fn try_push(&self, item: T) -> Result<(), T> {
        let mut guard = self.buffer.lock().unwrap();

        if guard.len() == self.capacity {
            return Err(item);
        }

        guard.push_back(item);
        self.not_empty.notify_one();
        Ok(())
    }

    fn try_pop(&self) -> Option<T> {
        let mut guard = self.buffer.lock().unwrap();

        let result = guard.pop_front();
        if result.is_some() {
            self.not_full.notify_one();
        }
        result
    }
}