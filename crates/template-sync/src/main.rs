mod args;
mod config;
mod threads;

fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use clap::Parser;
    use oc_exit::{ExitCause, ExitMonitor};
    use oc_log::{error, info};
    use threads::worker::WorkerThread;

    // Parse command-line arguments.
    let args = crate::args::Args::parse();

    // Block exit signals before any thread spawns.
    let exit = ExitMonitor::new();

    // Setup logging with a 1 MiB ring per thread.
    oc_log::init(1024 * 1024);

    // Log build information (as soon as possible).
    info!(version = oc_version::version_dynamic!(), "Build information");

    // Setup standard panic handling.
    let default_panic = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        default_panic(panic_info);

        error!(panic = panic_info.to_string(), "Application panic");
    }));

    // Parse config.
    let config: crate::config::Config =
        serde_yaml::from_slice(&oc_utils::fs::must_read(&args.config)).unwrap();
    info!(host = config.host, "Config loaded");

    // Setup app threads.
    let shutdown = Arc::new(AtomicBool::new(false));
    let threads = vec![WorkerThread::spawn(shutdown.clone())];
    for thread in &threads {
        info!(name = thread.thread().name().unwrap(), "Thread spawned");
    }

    // Wait for a signal or the first thread exit.
    let mut code = match exit.wait(&threads) {
        ExitCause::Signal(signal) => {
            info!(%signal, "Signal caught, stopping server");

            ExitCode::SUCCESS
        }
        ExitCause::Thread(index) => {
            error!(name = threads[index].thread().name().unwrap(), "Thread exited unexpectedly");

            ExitCode::FAILURE
        }
    };

    // Trigger shutdown.
    shutdown.store(true, Ordering::Relaxed);

    // Wait for all threads to exit; a panic fails the process.
    for thread in threads {
        let name = thread.thread().name().unwrap().to_string();
        let res = thread.join();
        info!(name, panicked = %res.is_err(), "Thread exited");
        if res.is_err() {
            code = ExitCode::FAILURE;
        }
    }

    // Flush logs.
    oc_log::assert_flush();

    code
}
