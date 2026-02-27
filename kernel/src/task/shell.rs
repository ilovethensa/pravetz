extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub mod shell_input {
    use alloc::string::String;
    use crate::devices::keyboard::ScancodeStream;
    use futures_util::stream::StreamExt;
    use pc_keyboard::{HandleControl, Keyboard, layouts::Us104Key, ScancodeSet1, KeyCode};

    pub async fn read_line() -> String {
        let mut scancodes = ScancodeStream::new();
        let mut keyboard = Keyboard::new(ScancodeSet1::new(), Us104Key, HandleControl::Ignore);
        let mut line = String::new();

        loop {
            let scancode = scancodes.next().await;
            if let Some(scancode) = scancode {
                if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
                    if let Some(key) = keyboard.process_keyevent(key_event) {
                        use pc_keyboard::DecodedKey;
                        match key {
                            DecodedKey::Unicode(c) => {
                                if c == '\n' {
                                    crate::println!();
                                    return line;
                                } else if c == '\r' {
                                    // Ignore carriage return
                                } else if c == '\x08' || c == '\x7f' {
                                    // Backspace
                                    if !line.is_empty() {
                                        line.pop();
                                        crate::print!("{}", c);
                                    }
                                } else if c.is_ascii() {
                                    line.push(c);
                                    crate::print!("{}", c);
                                }
                            }
                            DecodedKey::RawKey(key) => {
                                if key == KeyCode::Backspace {
                                    if !line.is_empty() {
                                        line.pop();
                                        crate::print!("\x08");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub async fn run_shell() {
    crate::graphics::framebuffer::clear();
    crate::println!("Welcome, user!");
    crate::println!();

    loop {
        crate::print!("> ");
        let input = shell_input::read_line().await;
        parse_command(&input);
    }
}

pub fn parse_command(input: &str) {
    let input = input.trim();
    if input.is_empty() {
        return;
    }

    let parts: Vec<&str> = input.splitn(2, ' ').collect();
    let command = parts[0];
    let args = parts.get(1).map(|s| *s).unwrap_or("");

    match command {
        "help" => help(),
        "echo" => echo(args),
        "clear" => clear(),
        "shutdown" => shutdown(),
        "fetch" => fetch(),
        _ => crate::println!("Unknown command: {}. Type 'help' for available commands.", command),
    }
}

fn help() {
    crate::println!("Available commands:");
    crate::println!("  help     - Show this help message");
    crate::println!("  echo     - Print text to the screen");
    crate::println!("            Usage: echo <text>");
    crate::println!("  clear    - Clear the screen");
    crate::println!("  shutdown - Shutdown the system");
    crate::println!("  fetch    - Display system information");
}

fn echo(args: &str) {
    crate::println!("{}", args);
}

fn clear() {
    crate::graphics::framebuffer::clear();
}

fn shutdown() {
    crate::println!("Shutting down...");
    crate::devices::shutdown::shutdown();
}

fn fetch() {
    crate::println!("");
    crate::println!("      __          ");
    crate::println!("     /  \\         ");
    crate::println!("    /    \\   __   ");
    crate::println!("   /  __  \\ /  \\  ");
    crate::println!("  /  /  \\  \\\\  /  ");
    crate::println!(" /  /    \\  \\\\/   ");
    crate::println!("/__/      \\_____\\  ");
    crate::println!("");
    crate::println!("  basic-os @ localhost");
    crate::println!("  -------------------");
    crate::println!("  OS:       basic-os (UEFI)");
    crate::println!("  Kernel:   Rust/x86_64");
    crate::println!("  Shell:    basic-shell 0.1.0");
    crate::println!("  Terminal: Framebuffer");
    crate::println!("");
}
