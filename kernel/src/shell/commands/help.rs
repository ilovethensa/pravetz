use alloc::string::String;

pub fn run(args: &[String]) {
    let _ = args;
    crate::println!("Available commands:");
    crate::println!("  help     - Show this help message");
    crate::println!("  echo     - Print text to the screen");
    crate::println!("            Usage: echo <text>");
    crate::println!("  clear    - Clear the screen");
    crate::println!("  shutdown - Shutdown the system");
    crate::println!("  fetch    - Display system information");
}
