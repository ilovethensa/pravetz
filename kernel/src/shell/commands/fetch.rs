use alloc::string::String;

pub fn run(args: &[String]) {
    let _ = args;
    crate::println!("");
    crate::println!("        __          ___       __");
    crate::println!("  |   /  \\     |    |     /  \\");
    crate::println!("  |  /    \\    |    |    /    \\");
    crate::println!("  | |  __  |   |    |   |  __  |");
    crate::println!("  | | /  \\ |   |    |   | /  \\ |");
    crate::println!("  | |/    \\|   |    |   |/    \\|");
    crate::println!("  | |      |   |    |   |      |");
    crate::println!("  |_|      |___|    |___|_      |");
    crate::println!("");
    crate::println!("  basic-os @ localhost");
    crate::println!("  ===================");
    crate::println!("   OS:    basic-os (UEFI)");
    crate::println!("   KERN:  Rust/x86_64");
    crate::println!("   SHELL: basic-shell 0.1.0");
    crate::println!("   TERM:  Framebuffer");
    crate::println!("   THEME: Amber Phosphor");
    crate::println!("");
    crate::println!("  uptime: ---");
    crate::println!("  memory: ---");
    crate::println!("");
}
