extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub mod commands;
pub use commands::run_command;

mod shell_input {
    use crate::hardware::keyboard::{ScancodeStream, decode_scancode};
    use alloc::string::String;
    use alloc::vec::Vec;
    use futures_util::stream::StreamExt;
    use pc_keyboard::{DecodedKey, KeyCode};

    pub async fn read_line(history: &mut Vec<String>) -> String {
        let mut scancodes = ScancodeStream::new();
        let mut line = String::new();
        let mut history_index = history.len(); // Start at "new" position

        loop {
            if let Some(scancode) = scancodes.next().await {
                if let Some(key) = decode_scancode(scancode) {
                    match key {
                        DecodedKey::Unicode(c) => match c {
                            '\n' => {
                                crate::println!();
                                return line;
                            }
                            '\x08' | '\x7f' => {
                                if !line.is_empty() {
                                    line.pop();
                                    crate::print!("\x08 \x08");
                                }
                            }
                            c if c.is_ascii() => {
                                line.push(c);
                                crate::print!("{}", c);
                            }
                            _ => {}
                        },
                        DecodedKey::RawKey(key) => {
                            match key {
                                // FIX: Changed UpArrow to Up
                                KeyCode::ArrowUp => {
                                    if history_index > 0 {
                                        history_index -= 1;
                                        // Clear current line
                                        let len = line.len();
                                        for _ in 0..len {
                                            crate::print!("\x08 \x08");
                                        }

                                        // Replace with history
                                        line = history[history_index].clone();
                                        crate::print!("{}", line);
                                    }
                                }
                                // FIX: Changed DownArrow to Down
                                KeyCode::ArrowDown => {
                                    if history_index < history.len() {
                                        history_index += 1;

                                        // Clear current line
                                        let len = line.len();
                                        for _ in 0..len {
                                            crate::print!("\x08 \x08");
                                        }

                                        if history_index < history.len() {
                                            line = history[history_index].clone();
                                            crate::print!("{}", line);
                                        } else {
                                            line.clear();
                                        }
                                    }
                                }
                                _ => {}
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
    let mut history: Vec<String> = Vec::new();

    loop {
        crate::print!("C:\\> ");
        let input = shell_input::read_line(&mut history).await;

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // Save non-duplicate history
        if history.last().map_or(true, |last| last != input) {
            history.push(String::from(input));
        }

        let parts: alloc::vec::Vec<&str> = input.split(' ').collect();
        if parts.is_empty() {
            continue;
        }

        let command = parts[0];
        let args: alloc::vec::Vec<alloc::string::String> = parts[1..]
            .iter()
            .map(|s| alloc::string::String::from(*s))
            .collect();

        crate::shell::run_command(command, &args);
    }
}
