use alloc::string::String;

pub fn run(args: &[String]) {
    let _ = args;
    crate::println!("Shutting down...");
    crate::hardware::shutdown::shutdown();
}
