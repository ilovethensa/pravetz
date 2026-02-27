#![no_std] // don't link the Rust standard library
#![no_main] // disable all Rust-level entry points

use bootloader_api::{config::Mapping, entry_point, BootInfo, BootloaderConfig};
extern crate alloc;
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use kernel::devices::keyboard;
use kernel::init;
use kernel::log;
use kernel::println;
use kernel::serial;
use kernel::task::executor;
use kernel::task::Task;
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

    loop {
        nop();
    }
}
entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    serial::init_serial();
    // Initialize the kernel (GDT, IDT, Heap, etc.)
    init(boot_info);

    log::info!("Kernel initialized successfully!");

    // --- BEGIN ALLOCATION TESTS ---
    log::info!("\n--- Testing Heap Allocations ---");

    // Test 1: Box
    let heap_value = Box::new(42);
    log::info!("Box created at {:p} with value {}", heap_value, *heap_value);

    // Test 2: Vector
    let mut vec = Vec::new();
    for i in 0..500 {
        vec.push(i);
    }
    log::info!(
        "Vec created with {} elements (first: {}, last: {})",
        vec.len(),
        vec[0],
        vec[vec.len() - 1]
    );

    // Test 3: String
    let string = String::from("Hello from the Heap!");
    log::info!("String: '{}'", string);

    // Test 4: Large allocation
    let large_vec = vec![0u8; 100_000];
    log::info!("Large vec created with length: {}", large_vec.len());

    log::info!("--- Heap Tests Passed! ---\n");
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
    log::info!("Final Box check: {}", *heap_value);
    log::info!("Launching executor...");
    let mut executor = executor::Executor::new();
    log::info!("Launching keyboard task...");
    executor.spawn(Task::new(keyboard::print_keypresses()));
    log::info!("System is online!");

    executor.run();
}

/// This function is called on panic.
#[panic_handler]
#[cfg(not(test))]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let _ = log::warn!("PANIC: {info}");
    kernel::hlt_loop();
}
