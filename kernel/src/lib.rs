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

pub fn init(boot_info: &'static mut BootInfo) {
    log::info!("Kernel initialization started.");

    // 1. Initialize GDT and IDT
    log::info!("Initializing GDT and IDT...");
    interrupts::init();
    log::info!("GDT and IDT initialized successfully.");

    // 2. Initialize Graphics
    log::info!("Initializing graphics...");
    if let Some(framebuffer) = boot_info.framebuffer.take() {
        let info = framebuffer.info();
        let buffer = framebuffer.into_buffer();
        drivers::graphics::init(buffer, info);
        log::info!(
            "Graphics initialized with framebuffer: {}x{}",
            info.width,
            info.height
        );
    } else {
        log::warn!("No framebuffer provided by bootloader; graphics initialization skipped.");
    }

    // 3. Initialize Memory Management (includes heap)
    log::info!("Initializing memory management...");
    let physical_memory_offset = boot_info
        .physical_memory_offset
        .take()
        .expect("Physical memory offset not provided by bootloader");
    let (mut mapper, mut allocator) =
        memory::init(&boot_info.memory_regions, physical_memory_offset);
    log::info!(
        "Memory management initialized with offset: {:#x}",
        physical_memory_offset
    );

    // 4. Initialize keyboard (needs heap initialized first)
    log::info!("Initializing keyboard...");
    crate::hardware::keyboard::init();
    log::info!("Keyboard initialized.");

    // 5. Initialize Drivers (APIC, Timer)
    log::info!("Initializing drivers (ACPI, APIC, Timer)...");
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
    log::info!("Drivers initialized successfully.");

    // 5. ACTIVATION: Enable interrupts (Start the timer!)
    log::info!("Enabling interrupts...");
    x86_64::instructions::interrupts::enable();

    log::info!("Timer activated. Interrupts enabled. Kernel initialization complete.");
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
