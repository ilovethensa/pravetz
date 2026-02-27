#![no_std] // don't link the Rust standard library
#![no_main] // disable all Rust-level entry points

use bootloader_api::{BootInfo, BootloaderConfig, config::Mapping, entry_point};
extern crate alloc;
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use core::fmt::Write;
use kernel::{init, println};

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    // Ask the bootloader to map physical memory at a dynamically chosen virtual address
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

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

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    let mut port = serial();

    // Initialize the kernel (GDT, IDT, Heap, etc.)
    init(boot_info);

    println!("Kernel initialized successfully!");

    // --- BEGIN ALLOCATION TESTS ---
    println!("\n--- Testing Heap Allocations ---");

    // Test 1: Box
    let heap_value = Box::new(42);
    println!("Box created at {:p} with value {}", heap_value, *heap_value);

    // Test 2: Vector
    let mut vec = Vec::new();
    for i in 0..500 {
        vec.push(i);
    }
    println!(
        "Vec created with {} elements (first: {}, last: {})",
        vec.len(),
        vec[0],
        vec[vec.len() - 1]
    );

    // Test 3: String
    let string = String::from("Hello from the Heap!");
    println!("String: '{}'", string);

    // Test 4: Large allocation
    let large_vec = vec![0u8; 100_000];
    println!("Large vec created with length: {}", large_vec.len());

    println!("--- Heap Tests Passed! ---\n");
    // --- END ALLOCATION TESTS ---

    println!(
        r#"
$$$$$$$\  $$$$$$$\   $$$$$$\  $$\    $$\ $$$$$$$$\ $$$$$$$$\ $$$$$$$$\
$$  __$$\ $$  __$$\ $$  __$$\ $$ |   $$ |$$  _____|\__$$  __|\____$$  |
$$ |  $$ |$$ |  $$ |$$ /  $$ |$$ |   $$ |$$ |         $$ |       $$  /
$$$$$$$  |$$$$$$$  |$$$$$$$$ |\$$\  $$  |$$$$$\       $$ |      $$  /
$$  ____/ $$  __$$< $$  __$$ | \$$\$$  / $$  __|      $$ |     $$  /
$$ |      $$ |  $$ |$$ |  $$ |  \$$$  /  $$ |         $$ |    $$  /
$$ |      $$ |  $$ |$$ |  $$ |   \$  /   $$$$$$$$\    $$ |   $$$$$$$$\
\__|      \__|  \__|\__|  \__|    \_/    \________|   \__|   \________|
"#
    );

    // Verify the box value is still valid (ensures heap wasn't corrupted)
    println!("Final Box check: {}", *heap_value);

    loop {}
}

/// This function is called on panic.
#[panic_handler]
#[cfg(not(test))]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let _ = writeln!(serial(), "PANIC: {info}");
    exit_qemu(QemuExitCode::Failed);
}
