//! Custom [`log::Log`] backend forwarding log records to open.mp `Core_Log`.
//!
//! Sends messages directly through the open.mp `Core_Log` C-API so output
//! matches the server's native log format without duplicate `env_logger` prefixes:
//! `[2026-03-08T07:16:11+0700] [Info] message`
//!

use log::{Level, Log, Metadata, Record, SetLoggerError};
use omprs_ecs_core::core::functions::Core_Log as log;
use omprs_ecs_core::queue_api_call;
use std::thread::ThreadId;

/// Logger forwarding `log` crate records to open.mp `Core_Log`.
///
/// Calls originating off the main thread are deferred via `queue_api_call`
/// so `Core_Log` always executes on the open.mp main thread.
pub struct OmpLogger {
    /// Maximum log level accepted by this logger.
    max_level: Level,
    /// `ThreadId` of the main thread where the logger was initialized.
    main_thread: ThreadId,
}

impl OmpLogger {
    /// Creates a new `OmpLogger` bound to the calling thread as the main thread.
    #[must_use]
    fn new(max_level: Level) -> Self {
        Self {
            max_level,
            main_thread: std::thread::current().id(),
        }
    }
}

impl Log for OmpLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.max_level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        // Format: "[LEVEL target] message" — `Core_Log` prepends the timestamp.
        let msg = format!(
            "[{:<5} {}] {}",
            record.level(),
            record.target(),
            record.args()
        );
        if std::thread::current().id() == self.main_thread {
            log(&msg);
        } else {
            queue_api_call(Box::new(move || {
                log(&msg);
            }));
        }
    }

    fn flush(&self) {}
}

/// Installs `OmpLogger` as the global logger for the `log` crate.
///
/// Call this inside `#[omprs_ecs::main]` after `init_functions()` has succeeded,
/// since `Core_Log` must be resolved before logging begins.
///
/// # Example
/// ```rust
/// #[omprs_ecs::main]
/// fn main() {
///     omprs_ecs::init_omp_logger(log::Level::Info);
///     log::info!("Hello from open.mp!");
/// }
/// ```
///
/// # Errors
/// Returns an error if a global logger has already been set.
pub fn init_omp_logger(max_level: Level) -> Result<(), SetLoggerError> {
    let logger = Box::new(OmpLogger::new(max_level));
    log::set_boxed_logger(logger)?;
    log::set_max_level(max_level.to_level_filter());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::OmpLogger;
    use log::{Level, Log, Metadata, Record};
    use std::sync::Arc;

    #[test]
    fn omp_logger_enabled_respects_max_level() {
        let logger = OmpLogger::new(Level::Info);
        assert!(logger.enabled(&Metadata::builder().level(Level::Error).build()));
        assert!(logger.enabled(&Metadata::builder().level(Level::Warn).build()));
        assert!(logger.enabled(&Metadata::builder().level(Level::Info).build()));
        assert!(!logger.enabled(&Metadata::builder().level(Level::Debug).build()));
        assert!(!logger.enabled(&Metadata::builder().level(Level::Trace).build()));
    }

    #[test]
    fn omp_logger_drops_disabled_record_and_flushes() {
        let logger = OmpLogger::new(Level::Info);
        let record = Record::builder()
            .args(format_args!("filtered debug message"))
            .level(Level::Debug)
            .target("test")
            .build();
        logger.log(&record);
        logger.flush();
    }

    #[test]
    fn omp_logger_queues_off_thread_log_to_api_queue() {
        let logger = Arc::new(OmpLogger::new(Level::Info));
        let worker_logger = Arc::clone(&logger);
        std::thread::spawn(move || {
            let record = Record::builder()
                .args(format_args!("hello from worker"))
                .level(Level::Info)
                .target("worker")
                .build();
            worker_logger.log(&record);
        })
        .join()
        .expect("worker thread panicked");

        assert!(omprs_ecs_core::runtime::api_queue_len() >= 1);
    }
}
