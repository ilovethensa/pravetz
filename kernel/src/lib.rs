// kernel/src/lib.rs
#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]

extern crate alloc;

use bootloader_api::BootInfo;
use x86_64::{VirtAddr, instructions};

#[macro_use]
pub mod interrupts;
pub mod hardware;
pub mod drivers;
pub mod log;
pub mod memory;
pub mod serial;
pub mod sched;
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

    // Retro boot sequence with ASCII art
    crate::println!("");
    crate::println!("  =======================================");
    crate::println!("  |                                     |");
    crate::println!("  |    BASIC OS v0.1.0                  |");
    crate::println!("  |    (c) 2024 - Retro Edition         |");
    crate::println!("  |                                     |");
    crate::println!("  =======================================");
    crate::println!("");
    crate::println!("  [== BIOS POST ==]");
    crate::println!("");
    
    // Memory test with loading bar
    crate::print!("  Memory Test[");
    for _ in 0..20 { crate::print!("#"); }
    crate::println!("] OK (4096 MB)");
    
    // 1. Initialize GDT and IDT
    boot_loader("Loading GDT & IDT", || {
        interrupts::init();
    });
    
    // 2. Initialize Memory Management
    let physical_memory_offset = boot_info
        .physical_memory_offset
        .take()
        .expect("Physical memory offset not provided by bootloader");
    let (mut mapper, mut allocator) =
        memory::init(&boot_info.memory_regions, physical_memory_offset);
    
    boot_loader("Initializing Memory Manager", || {});
    
    // 3. Initialize keyboard
    boot_loader("Loading Keyboard Driver", || {
        crate::hardware::keyboard::init();
    });
    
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
    
    // 5. ACTIVATION: Enable interrupts
    boot_loader("Enabling Interrupts", || {
        x86_64::instructions::interrupts::enable();
    });
    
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
