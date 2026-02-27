// kernel/src/lib.rs
#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]

extern crate alloc; // 1. Import the alloc crate

use bootloader_api::BootInfo;
use x86_64::VirtAddr;

#[macro_use]
pub mod interrupts;
pub mod graphics;
pub mod memory;

// 3. Handle allocation errors (optional but recommended)
#[alloc_error_handler]
fn alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Allocation error: {:?}", layout)
}

pub fn init(boot_info: &'static mut BootInfo) {
    interrupts::init();

    // Graphics Init
    if let Some(framebuffer) = boot_info.framebuffer.take() {
        let info = framebuffer.info();
        let buffer = framebuffer.into_buffer();
        graphics::init(buffer, info);
    }

    // Memory Init
    let physical_memory_offset = boot_info.physical_memory_offset.take().unwrap();

    // This call initializes the HEAP used by the global allocator above
    memory::init(&boot_info.memory_regions, physical_memory_offset);
}
