use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::available_parallelism;

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

#[allow(clippy::new_without_default)]
impl ThreadPool {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let size = available_parallelism().unwrap().get() / 2;
        let mut threads = Vec::with_capacity(size);
        let arc_receiver = Arc::new(Mutex::new(rx));

        for i in 0..size {
            threads.push(Worker::new(i as u32, arc_receiver.clone()));
        }

        Self {
            workers: threads,
            sender: tx,
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.send(job).unwrap();
    }
}

pub fn add_number(num1: u32, num2: u32) -> u32 {
    num1 + num2
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        for worker in self.workers.drain(..) {
            println!("Shutting down worker: {}", worker.id);

            // Handle double panic
            worker.thread.join().unwrap();
        }
    }
}

use std::thread::{self, JoinHandle};

pub struct Worker {
    pub id: u32,
    thread: JoinHandle<()>,
}

impl Worker {
    pub fn new(id: u32, rx: Arc<Mutex<Receiver<Job>>>) -> Self {
        Self {
            id,
            thread: thread::spawn(move || {
                loop {
                    let job = rx.lock().unwrap().recv().unwrap();

                    println!("Worker {id} got a job; executing.");

                    job();
                }
            }),
        }
    }
}
