use alloc::string::String;

pub fn run(args: &[String]) -> i32 {
    let show_all = args.iter().any(|a| a == "-a" || a == "--all");

    crate::println!("");
    crate::println!("\x1b[1;4mCommand History:\x1b[0m");
    crate::println!("");

    if !show_all {
        crate::println!("\x1b[90m(Use 'history -a' to see all commands)\x1b[0m");
    }
    crate::println!("");

    let history = crate::shell::commands::HISTORY.lock();

    if history.is_empty() {
        crate::println!("\x1b[90mNo commands in history.\x1b[0m");
        crate::println!("");
        return 0;
    }

    for (i, cmd) in history.iter().enumerate() {
        if show_all || i >= history.len().saturating_sub(10) {
            crate::println!("  \x1b[33m{:4}\x1b[0m  {}", i + 1, cmd);
        }
    }
    crate::println!("");
    0
}
