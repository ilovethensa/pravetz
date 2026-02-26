#![no_std]
#![feature(abi_x86_interrupt)]
#[macro_use]
pub mod framebuffer;
pub mod gdt;
pub mod interrupts;

pub fn init(framebuffer: &'static mut [u8], info: bootloader_api::info::FrameBufferInfo) {
    gdt::init();
    framebuffer::init(framebuffer, info);
    interrupts::init_idt();
}
