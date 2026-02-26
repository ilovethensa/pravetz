#![no_std] // don't link the Rust standard library
#![no_main] // disable all Rust-level entry points

use bootloader_api::{BootInfo, entry_point};
use core::fmt::Write;

#[macro_use]
mod framebuffer;
use framebuffer::init;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum QemuExitCode {
    Success = 0x10,
    Failed = 0x11,
}

pub fn exit_qemu(exit_code: QemuExitCode) -> ! {
    use x86_64::instructions::{nop, port::Port};

    unsafe {
        let mut port = Port::new(0xf4);
        port.write(exit_code as u32);
    }

    loop {
        nop();
    }
}

pub fn serial() -> uart_16550::SerialPort {
    let mut port = unsafe { uart_16550::SerialPort::new(0x3F8) };
    port.init();
    port
}

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    let mut port = serial();

    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        let info = framebuffer.info();
        init(framebuffer.buffer_mut(), info);
    }
    println!(
        r#"
 /$$$$$$$  /$$$$$$$   /$$$$$$  /$$    /$$ /$$$$$$$$ /$$$$$$$$ /$$$$$$$$
| $$__  $$| $$__  $$ /$$__  $$| $$   | $$| $$_____/|__  $$__/|_____ $$
| $$  \ $$| $$  \ $$| $$  \ $$| $$   | $$| $$         | $$        /$$/
| $$$$$$$/| $$$$$$$/| $$$$$$$$|  $$ / $$/| $$$$$      | $$       /$$/
| $$____/ | $$__  $$| $$__  $$ \  $$ $$/ | $$__/      | $$      /$$/
| $$      | $$  \ $$| $$  | $$  \  $$$/  | $$         | $$     /$$/
| $$      | $$  | $$| $$  | $$   \  $/   | $$$$$$$$   | $$    /$$$$$$$$
|__/      |__/  |__/|__/  |__/    \_/    |________/   |__/   |________/
"#
    );
    println!("Entered kernel!");
    println!("=(^.^)= meow");
    println!("Now I can print as much as I want!");

    writeln!(port, "\n=(^.^)= meow\n").unwrap();

    loop {}
}

/// This function is called on panic.
#[panic_handler]
#[cfg(not(test))]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let _ = writeln!(serial(), "PANIC: {info}");
    exit_qemu(QemuExitCode::Failed);
}
