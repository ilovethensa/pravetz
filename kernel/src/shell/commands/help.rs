use alloc::string::String;

pub fn run(args: &[String]) {
    let _ = args;
    crate::println!("\x1b[1m\x1b[97mAvailable commands:\x1b[0m");
    crate::print!("\x1b[36m  help\x1b[0m     ");
    crate::println!("- Show this help message");
    crate::print!("\x1b[36m  echo\x1b[0m    ");
    crate::println!("- Print text to the screen");
    crate::print!("\x1b[36m  echo\x1b[0m    ");
    crate::println!("\x1b[90mUsage: echo <text>\x1b[0m");
    crate::print!("\x1b[36m  clear\x1b[0m    ");
    crate::println!("- Clear the screen");
    crate::print!("\x1b[36m  shutdown\x1b[0m");
    crate::println!("- Shutdown the system");
    crate::print!("\x1b[36m  fetch\x1b[0m    ");
    crate::println!("- Display system information");
}
