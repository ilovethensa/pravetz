use alloc::string::String;

pub fn run(args: &[String]) {
    for arg in args {
        crate::print!("{} ", arg);
    }
    crate::println!();
}
