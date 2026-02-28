// kernel/src/log.rs

use crate::serial::_println_serial;

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {{
        let args = format_args!($($arg)*);
        $crate::print!("\x1b[93m[WARN]\x1b[0m ");
        $crate::println!("{}", args);
        $crate::serial::_println_serial(format_args!("[WARN] {}", args));
    }};
}
pub use log_warn as warn;

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        let args = format_args!($($arg)*);
        $crate::print!("\x1b[91m[ERROR]\x1b[0m ");
        $crate::println!("{}", args);
        $crate::serial::_println_serial(format_args!("[ERROR] {}", args));
    }};
}
pub use error;

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        let args = format_args!($($arg)*);
        $crate::print!("\x1b[94m[INFO]\x1b[0m ");
        $crate::println!("{}", args);
        $crate::serial::_println_serial(format_args!("[INFO] {}", args));
    }};
}
pub use info;
