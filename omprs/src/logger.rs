//! OmpLogger — Custom `log::Log` backend สำหรับ open.mp gamemode
//!
//! ส่ง log ผ่าน `Core_Log` C-API ของ open.mp โดยตรง
//! ทำให้ output มี format เดียวกันกับ server log:
//! `[2026-03-08T07:16:11+0700] [Info] ข้อความ`
//! โดยไม่มี prefix ซ้อนจาก env_logger

use log::{Level, Log, Metadata, Record, SetLoggerError};
use omprs_core::core::functions::Core_Log as log;
use omprs_core::queue_api_call;
use std::thread::ThreadId;

/// Logger ที่ forward `log` crate ไปยัง open.mp `Core_Log` C-API
///
/// หากถูกเรียกจากเธรดอื่นที่ไม่ใช่ Main Thread จะส่งเข้า `queue_api_call`
/// เพื่อให้ `Core_Log` ถูกรันบน Main Thread ของ open.mp เสมอ
pub struct OmpLogger {
    /// ระดับ log สูงสุดที่จะส่งผ่าน
    max_level: Level,
    /// ThreadId ของ Main Thread ที่ติดตั้ง logger
    main_thread: ThreadId,
}

impl OmpLogger {
    /// สร้าง OmpLogger ใหม่พร้อมกำหนด max log level และบันทึก ThreadId ของ Main Thread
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

        // format: "[LEVEL target] message" → Core_Log จะเพิ่ม timestamp ให้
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

/// ติดตั้ง OmpLogger เป็น global logger สำหรับ `log` crate
///
/// ควรเรียกในฟังก์ชัน `#[omprs::main]` หลังจาก `init_functions()` ถูกเรียกแล้ว
/// เพราะ `Core_Log` จะต้องถูก load ก่อน
///
/// # Example
/// ```rust
/// #[omprs::main]
/// fn main() {
///     omprs::init_omp_logger(log::Level::Info);
///     log::info!("Hello from open.mp!");
/// }
/// ```
///
/// # Errors
/// คืน error ถ้ามีการ set logger ไปแล้วก่อนหน้า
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

        assert!(omprs_core::runtime::api_queue_len() >= 1);
    }
}
