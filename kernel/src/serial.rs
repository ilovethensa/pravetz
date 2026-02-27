// kernel/src/serial.rs
use core::fmt::Write;
use spin::Mutex;
use uart_16550::SerialPort;

pub static SERIAL: Mutex<Option<SerialPort>> = Mutex::new(None);

pub fn init_serial() {
    let mut serial_port = unsafe { SerialPort::new(0x3F8) };
    serial_port.init();
    *SERIAL.lock() = Some(serial_port);
}

#[doc(hidden)]
pub fn _print_serial(args: core::fmt::Arguments) {
    if let Some(port) = SERIAL.lock().as_mut() {
        let _ = port.write_fmt(args);
    }
}

#[doc(hidden)]
pub fn _println_serial(args: core::fmt::Arguments) {
    if let Some(port) = SERIAL.lock().as_mut() {
        let _ = writeln!(port, "{}", args);
    }
}
