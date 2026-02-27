extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub mod commands;
pub use commands::run_command;

mod shell_input {
    use crate::hardware::keyboard::{ScancodeStream, decode_scancode};
    use alloc::string::String;
    use futures_util::stream::StreamExt;
    use pc_keyboard::DecodedKey;

    pub async fn read_line() -> String {
        let mut scancodes = ScancodeStream::new();
        let mut line = String::new();

        loop {
            // Wait for scancode
            if let Some(scancode) = scancodes.next().await {
                // Decode using global state
                if let Some(key) = decode_scancode(scancode) {
                    match key {
                        DecodedKey::Unicode(c) => {
                            match c {
                                '\n' => {
                                    crate::println!();
                                    return line;
                                }
                                '\x08' | '\x7f' => {
                                    // Backspace
                                    if !line.is_empty() {
                                        line.pop();
                                        // Visual backspace (move back, print space, move back)
                                        crate::print!("\x08 \x08");
                                    }
                                }
                                c if c.is_ascii() => {
                                    line.push(c);
                                    crate::print!("{}", c);
                                }
                                _ => {} // Ignore other unicode
                            }
                        }
                        DecodedKey::RawKey(key) => {
                            // Handle raw keys if needed, e.g., Arrow keys
                            let _ = key;
                        }
                    }
                }
            }
        }
    }
}

pub async fn run_shell() {
    crate::drivers::graphics::framebuffer::clear();

    loop {
        crate::print!("C:\\> ");

        // Save the position where input starts (to prevent backspacing over prompt)
        // This is a bit tricky with the current Writer structure, but for now
        // read_line handles empty string check.

        let input = shell_input::read_line().await;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        // Simple parsing
        let parts: Vec<&str> = input.split(' ').collect();
        if parts.is_empty() {
            continue;
        }

        let command = parts[0];
        let args: Vec<String> = parts[1..].iter().map(|s| String::from(*s)).collect();

        crate::shell::run_command(command, &args);
    }
}
