use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

pub(crate) struct WorkerThread {
    shutdown: Arc<AtomicBool>,
}

impl WorkerThread {
    pub(crate) fn spawn(shutdown: Arc<AtomicBool>) -> JoinHandle<()> {
        std::thread::Builder::new()
            .name("Worker".to_string())
            .spawn(move || {
                Self { shutdown }.run();
            })
            .unwrap()
    }

    fn run(self) {
        while !self.shutdown.load(Ordering::Relaxed) {
            std::hint::spin_loop();
        }
    }
}
