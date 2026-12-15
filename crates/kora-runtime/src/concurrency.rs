//! Advanced Concurrency Primitives for Kora:
//! Hierarchical Cooperative `CancellationToken` Trees and Bounded `CpuThreadPool` with `parallel_map`.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use tokio::sync::watch;

/// Hierarchical cooperative cancellation token (cancelling a parent cancels all child tokens).
#[derive(Clone)]
pub struct CancellationToken {
    tx: Arc<watch::Sender<bool>>,
    rx: watch::Receiver<bool>,
    children: Arc<Mutex<Vec<CancellationToken>>>,
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self::new()
    }
}

impl CancellationToken {
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(false);
        Self {
            tx: Arc::new(tx),
            rx,
            children: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Creates a child token that automatically cancels when this parent token is cancelled.
    pub fn child_token(&self) -> Self {
        let child = Self::new();
        if self.is_cancelled() {
            child.cancel();
        } else {
            self.children.lock().unwrap().push(child.clone());
        }
        child
    }

    pub fn cancel(&self) {
        let _ = self.tx.send(true);
        let kids = self.children.lock().unwrap().clone();
        for child in kids {
            child.cancel();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        *self.rx.borrow()
    }

    /// Suspends asynchronously until this token (or an ancestor) is cancelled.
    pub async fn cancelled(&self) {
        let mut rx = self.rx.clone();
        while !*rx.borrow() {
            if rx.changed().await.is_err() {
                break;
            }
        }
    }
}

type Job = Box<dyn FnOnce() + Send + 'static>;

/// Bounded OS worker thread pool for CPU-intensive parallel execution without blocking Tokio async workers.
pub struct CpuThreadPool {
    sender: Option<mpsc::Sender<Job>>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl CpuThreadPool {
    pub fn new(num_threads: usize) -> Self {
        let count = num_threads.max(1);
        let (tx, rx) = mpsc::channel::<Job>();
        let shared_rx = Arc::new(Mutex::new(rx));
        let mut workers = Vec::with_capacity(count);

        for _ in 0..count {
            let rx_clone = Arc::clone(&shared_rx);
            let handle = thread::spawn(move || {
                loop {
                    let job = {
                        let guard = rx_clone.lock().unwrap();
                        guard.recv()
                    };
                    match job {
                        Ok(task) => task(),
                        Err(_) => break,
                    }
                }
            });
            workers.push(handle);
        }

        Self {
            sender: Some(tx),
            workers,
        }
    }

    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }

    pub fn execute<F>(&self, task: F) -> Result<(), String>
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender
            .as_ref()
            .ok_or_else(|| "thread pool is shutting down".to_string())?
            .send(Box::new(task))
            .map_err(|e| format!("thread pool dispatch failed: {e}"))
    }

    /// Maps `items` in parallel across the worker pool while preserving exact input order.
    pub fn parallel_map<T, R, F>(&self, items: Vec<T>, mapper: F) -> Vec<R>
    where
        T: Send + 'static,
        R: Send + 'static,
        F: Fn(T) -> R + Send + Sync + 'static,
    {
        let total = items.len();
        if total == 0 {
            return Vec::new();
        }
        let mapper = Arc::new(mapper);
        let (res_tx, res_rx) = mpsc::channel::<(usize, R)>();

        for (idx, item) in items.into_iter().enumerate() {
            let tx = res_tx.clone();
            let f = Arc::clone(&mapper);
            let _ = self.execute(move || {
                let out = f(item);
                let _ = tx.send((idx, out));
            });
        }
        drop(res_tx);

        let mut collected: Vec<(usize, R)> = res_rx.into_iter().collect();
        collected.sort_by_key(|(idx, _)| *idx);
        collected.into_iter().map(|(_, val)| val).collect()
    }
}

impl Drop for CpuThreadPool {
    fn drop(&mut self) {
        self.sender.take();
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hierarchical_cancellation_token_propagates_to_children() {
        let root = CancellationToken::new();
        let child = root.child_token();
        let grandchild = child.child_token();
        assert!(!grandchild.is_cancelled());

        let gc_wait = grandchild.clone();
        let waiter = tokio::spawn(async move {
            gc_wait.cancelled().await;
            true
        });

        root.cancel();
        assert!(child.is_cancelled());
        assert!(grandchild.is_cancelled());
        assert!(waiter.await.unwrap());
    }

    #[test]
    fn cpu_thread_pool_parallel_map_preserves_order() {
        let pool = CpuThreadPool::new(4);
        let input: Vec<i64> = (1..=32).collect();
        let squared = pool.parallel_map(input, |x| x * x);
        assert_eq!(squared.len(), 32);
        assert_eq!(squared[0], 1);
        assert_eq!(squared[31], 1024);
    }
}
