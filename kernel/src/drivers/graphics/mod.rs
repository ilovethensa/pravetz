use bootloader_api::info::FrameBufferInfo;

pub mod colors;
pub mod framebuffer;
pub fn init(framebuffer: &'static mut [u8], info: FrameBufferInfo) {
    framebuffer::init(framebuffer, info)
}
