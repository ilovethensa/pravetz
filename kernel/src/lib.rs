#![no_std]
#![feature(abi_x86_interrupt)]

pub mod framebuffer;
pub mod interrupts;

pub fn init(framebuffer: &'static mut [u8], info: bootloader_api::info::FrameBufferInfo) {
    framebuffer::init(framebuffer, info);
    interrupts::init_idt();
}
