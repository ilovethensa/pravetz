// kernel/src/lib.rs
#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]

extern crate alloc;

use bootloader_api::BootInfo;
use x86_64::{VirtAddr, instructions};

#[macro_use]
pub mod interrupts;
pub mod drivers;
pub mod hardware;
pub mod log;
pub mod memory;
pub mod sched;
pub mod serial;
pub mod shell;

pub use drivers::graphics;

#[alloc_error_handler]
fn alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Allocation error: {:?}", layout)
}

fn boot_loader(label: &str, f: impl FnOnce()) {
    crate::print!("  {}...", label);
    f();
    crate::println!(" OK")
}

pub fn init(boot_info: &'static mut BootInfo) {
    // Initialize graphics first for boot messages
    if let Some(framebuffer) = boot_info.framebuffer.take() {
        let info = framebuffer.info();
        let buffer = framebuffer.into_buffer();
        drivers::graphics::init(buffer, info);
    }

    let total_steps = 5;

    // Draw initial empty progress bar
    crate::drivers::graphics::framebuffer::draw_boot_progress(0, total_steps);

    // 1. Initialize GDT and IDT
    boot_loader("Loading GDT & IDT", || {
        interrupts::init();
    });
    crate::drivers::graphics::framebuffer::draw_boot_progress(1, total_steps);

    // 2. Initialize Memory Management
    let physical_memory_offset = boot_info
        .physical_memory_offset
        .take()
        .expect("Physical memory offset not provided by bootloader");
    let (mut mapper, mut allocator) =
        memory::init(&boot_info.memory_regions, physical_memory_offset);

    boot_loader("Initializing Memory Manager", || {});
    crate::drivers::graphics::framebuffer::draw_boot_progress(2, total_steps);

    // 3. Initialize keyboard
    boot_loader("Loading Keyboard Driver", || {
        crate::hardware::keyboard::init();
    });
    crate::drivers::graphics::framebuffer::draw_boot_progress(3, total_steps);

    // 4. Initialize Drivers (APIC, Timer)
    let rsdp_addr = boot_info
        .rsdp_addr
        .take()
        .expect("Failed to find RSDP address");

    unsafe {
        drivers::init(
            rsdp_addr as usize,
            VirtAddr::new(physical_memory_offset),
            &mut mapper,
            &mut allocator,
        );
    }
    boot_loader("Loading ACPI & APIC", || {});
    crate::drivers::graphics::framebuffer::draw_boot_progress(4, total_steps);

    // 5. ACTIVATION: Enable interrupts
    boot_loader("Enabling Interrupts", || {
        x86_64::instructions::interrupts::enable();
    });
    crate::drivers::graphics::framebuffer::draw_boot_progress(5, total_steps);

    crate::println!("");
    crate::println!("  +----------------------------------+");
    crate::println!("  |         SYSTEM READY             |");
    crate::println!("  +----------------------------------+");
    crate::println!("");
    crate::println!("Type 'help' for commands.");
    crate::println!("");
}

pub fn serial() -> uart_16550::SerialPort {
    let mut port = unsafe { uart_16550::SerialPort::new(0x3F8) };
    port.init();
    port
}

pub fn hlt_loop() -> ! {
    loop {
        instructions::hlt();
    }
}
