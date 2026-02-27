use alloc::string::String;

pub fn run(args: &[String]) {
    let _ = args;
    crate::drivers::graphics::framebuffer::clear();
}
