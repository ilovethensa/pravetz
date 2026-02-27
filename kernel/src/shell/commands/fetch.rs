use alloc::string::String;

pub fn run(args: &[String]) {
    let _ = args;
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
