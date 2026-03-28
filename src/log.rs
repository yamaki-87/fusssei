use simple_logger::SimpleLogger;

pub fn logger_init() {
    let log_level = if cfg!(debug_assertions) {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };

    SimpleLogger::new().with_level(log_level).init().unwrap();
}
