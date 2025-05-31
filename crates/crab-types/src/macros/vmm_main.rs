//! CLI main function macros
//! 
//! Provides macros for setting up CLI applications with standard
//! logging, panic handling, and error reporting.

/// Generate a main function with standard VMM setup
/// 
/// # Example
/// ```rust
/// #[derive(Parser)]
/// struct CrabOpts {
///     #[arg(long)]
///     kernel: PathBuf,
/// }
/// 
/// impl CrabOpts {
///     fn run(self) -> Result<()> {
///         // Implementation
///         Ok(())
///     }
/// }
/// 
/// vmm_main!(CrabOpts);
/// ```
#[macro_export]
macro_rules! vmm_main {
    ($app:ident) => {
        fn main() {
            // Initialize logging
            env_logger::init();
            
            // Set up panic hook for better error reporting
            std::panic::set_hook(Box::new(|panic_info| {
                eprintln!("fatal: {}", panic_info);
                std::process::exit(1);
            }));
            
            // Parse command line arguments
            let opts = $app::parse();
            
            // Run the application and handle errors
            if let Err(e) = $app::run(opts) {
                eprintln!("error: {}", e);
                
                // Print error chain if available
                let mut source = e.source();
                while let Some(err) = source {
                    eprintln!("  caused by: {}", err);
                    source = err.source();
                }
                
                std::process::exit(1);
            }
        }
    };
}

/// Generate a main function with custom logging configuration
/// 
/// # Example
/// ```rust
/// vmm_main_with_logging!(CrabOpts, {
///     level: "debug",
///     format: "json",
///     file: Some("vmm.log"),
/// });
/// ```
#[macro_export]
macro_rules! vmm_main_with_logging {
    ($app:ident, {
        level: $level:expr,
        format: $format:expr,
        file: $file:expr $(,)?
    }) => {
        fn main() {
            // Configure logging based on parameters
            let mut builder = env_logger::Builder::new();
            builder.filter_level(log::LevelFilter::from_str($level).unwrap_or(log::LevelFilter::Info));
            
            match $format {
                "json" => {
                    builder.format(|buf, record| {
                        use std::io::Write;
                        writeln!(buf, r#"{{"timestamp":"{}","level":"{}","target":"{}","message":"{}"}}"#,
                            chrono::Utc::now().to_rfc3339(),
                            record.level(),
                            record.target(),
                            record.args())
                    });
                }
                "compact" => {
                    builder.format_timestamp_millis();
                }
                _ => {} // Use default format
            }
            
            if let Some(file_path) = $file {
                let file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(file_path)
                    .expect("Failed to open log file");
                builder.target(env_logger::Target::Pipe(Box::new(file)));
            }
            
            builder.init();
            
            // Set up panic hook
            std::panic::set_hook(Box::new(|panic_info| {
                log::error!("Panic occurred: {}", panic_info);
                eprintln!("fatal: {}", panic_info);
                std::process::exit(1);
            }));
            
            let opts = $app::parse();
            
            if let Err(e) = $app::run(opts) {
                log::error!("Application error: {}", e);
                eprintln!("error: {}", e);
                
                let mut source = e.source();
                while let Some(err) = source {
                    log::error!("  caused by: {}", err);
                    eprintln!("  caused by: {}", err);
                    source = err.source();
                }
                
                std::process::exit(1);
            }
        }
    };
}

/// Generate a test-friendly main function that can return errors
/// 
/// # Example
/// ```rust
/// vmm_main_testable!(CrabOpts);
/// 
/// #[cfg(test)]
/// mod tests {
///     use super::*;
///     
///     #[test]
///     fn test_app() {
///         let opts = CrabOpts { /* test data */ };
///         assert!(CrabOpts::run(opts).is_ok());
///     }
/// }
/// ```
#[macro_export]
macro_rules! vmm_main_testable {
    ($app:ident) => {
        fn main() {
            if let Err(e) = run_app() {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }
        }
        
        fn run_app() -> Result<(), Box<dyn std::error::Error>> {
            env_logger::init();
            let opts = $app::parse();
            $app::run(opts)?;
            Ok(())
        }
    };
}

/// Generate signal handling for graceful shutdown
/// 
/// # Example
/// ```rust
/// vmm_main_with_signals!(CrabOpts, {
///     SIGINT => graceful_shutdown,
///     SIGTERM => graceful_shutdown,
/// });
/// ```
#[macro_export]
macro_rules! vmm_main_with_signals {
    ($app:ident, { $( $signal:ident => $handler:ident ),+ $(,)? }) => {
        fn main() {
            env_logger::init();
            
            // Set up signal handlers
            $(
                let $handler = Arc::new(AtomicBool::new(false));
                let handler_clone = $handler.clone();
                ctrlc::set_handler(move || {
                    handler_clone.store(true, Ordering::SeqCst);
                }).expect("Error setting signal handler");
            )+
            
            std::panic::set_hook(Box::new(|panic_info| {
                eprintln!("fatal: {}", panic_info);
                std::process::exit(1);
            }));
            
            let opts = $app::parse();
            
            if let Err(e) = $app::run(opts) {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }
        }
    };
}

/// Generate a main function with performance profiling
/// 
/// # Example
/// ```rust
/// vmm_main_with_profiling!(CrabOpts, profile_file: "vmm-profile.json");
/// ```
#[macro_export]
macro_rules! vmm_main_with_profiling {
    ($app:ident, profile_file: $profile_file:expr) => {
        fn main() {
            env_logger::init();
            
            // Start profiling
            let _guard = pprof::ProfilerGuard::new(100).unwrap();
            
            std::panic::set_hook(Box::new(|panic_info| {
                eprintln!("fatal: {}", panic_info);
                std::process::exit(1);
            }));
            
            let opts = $app::parse();
            let result = $app::run(opts);
            
            // Save profile data
            if let Ok(report) = _guard.report().build() {
                let file = std::fs::File::create($profile_file).unwrap();
                report.flamegraph(file).unwrap();
                eprintln!("Profile saved to {}", $profile_file);
            }
            
            if let Err(e) = result {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }
        }
    };
}