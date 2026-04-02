use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::available_parallelism;

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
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
            sender: Some(tx),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        if let Some(sender) = &self.sender {
            sender.send(job).unwrap();
        };
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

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
                    match rx.lock().unwrap().recv() {
                        Ok(job) => {
                            println!("Worker {id} got a job; executing.");
                            job();
                        }
                        Err(_) => {
                            // TODO: add custom error
                            println!("Error at handling job");
                            break;
                        }
                    }
                }
            }),
        }
    }
}
