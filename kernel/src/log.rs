// kernel/src/log.rs

use crate::serial::_println_serial;

// Add #[macro_export] to each definition
#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {{
        let args = format_args!($($arg)*);
        $crate::println!("[WARN] {}", args);
        $crate::serial::_println_serial(format_args!("[WARN] {}", args));
    }};
}
pub use log_warn as warn;

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        let args = format_args!($($arg)*);
        $crate::println!("[ERROR] {}", args);
        $crate::serial::_println_serial(format_args!("[ERROR] {}", args));
    }};
}
pub use error;

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        let args = format_args!($($arg)*);
        $crate::println!("[INFO] {}", args);
        $crate::serial::_println_serial(format_args!("[INFO] {}", args));
    }};
}
pub use info;
