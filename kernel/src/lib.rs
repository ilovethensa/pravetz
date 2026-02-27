#![no_std]
#![feature(abi_x86_interrupt)]

use bootloader_api::BootInfo;
#[macro_use]
pub mod interrupts;
pub mod graphics;
pub mod memory;
// lib.rs
// Change signature to take boot_info directly

pub fn init(boot_info: &'static mut BootInfo) {
    interrupts::init();

    // Graphics setup
    if let Some(framebuffer) = boot_info.framebuffer.take() {
        let info = framebuffer.info();
        let buffer = framebuffer.into_buffer();
        graphics::init(buffer, info);
    }

    // Memory setup
    // This will now work because the config provides the offset
    let physical_memory_offset = boot_info.physical_memory_offset.take().unwrap();
    memory::init(&boot_info.memory_regions, physical_memory_offset);
}
