extern crate alloc;
use alloc::string::String;

pub mod commands;
pub use commands::run_command;

mod shell_input {
    use alloc::string::String;
    use crate::hardware::keyboard::ScancodeStream;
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
    crate::drivers::graphics::framebuffer::clear();
    crate::println!("Welcome, user!");
    crate::println!();

    loop {
        crate::print!("> ");
        let input = shell_input::read_line().await;
        
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        
        let parts: alloc::vec::Vec<&str> = input.split(' ').collect();
        let command = parts[0];
        let args: alloc::vec::Vec<alloc::string::String> = parts[1..]
            .iter()
            .map(|s| alloc::string::String::from(*s))
            .collect();
        
        crate::shell::run_command(command, &args);
    }
}
