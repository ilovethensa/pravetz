extern crate alloc;

pub mod clear;
pub mod echo;
pub mod fetch;
pub mod help;
pub mod shutdown;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

type CommandFn = fn(&[String]);

pub struct Command {
    name: &'static str,
    func: CommandFn,
}

pub fn get_commands() -> Vec<Command> {
    vec![
        Command {
            name: "help",
            func: help::run,
        },
        Command {
            name: "echo",
            func: echo::run,
        },
        Command {
            name: "clear",
            func: clear::run,
        },
        Command {
            name: "shutdown",
            func: shutdown::run,
        },
        Command {
            name: "fetch",
            func: fetch::run,
        },
    ]
}

pub fn run_command(command: &str, args: &[String]) {
    let commands = get_commands();

    for cmd in commands {
        if cmd.name == command {
            (cmd.func)(args);
            return;
        }
    }

    crate::println!(
        "Unknown command: {}. Type 'help' for available commands.",
        command
    );
}
