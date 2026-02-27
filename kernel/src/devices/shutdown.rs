use x86_64::instructions::port::Port;

pub fn shutdown() {
    unsafe {
        // ACPI shutdown via PM1a control register
        // SLP_TYP = 5 (S5), SLP_EN = 1
        let pm1a_control: u16 = 0x1C4;
        let value: u16 = (5 << 10) | (1 << 13);

        Port::<u16>::new(0x400).write(0); // Disable ACPI
        Port::<u16>::new(pm1a_control).write(value);
    }

    // If we get here, ACPI didn't work - try QEMU exit
    crate::println!("ACPI shutdown failed, exiting QEMU...");
    qemu_exit();
}

fn qemu_exit() {
    use x86_64::instructions::port::Port;
    // Exit with code 0 (success)
    unsafe {
        Port::<u32>::new(0xf4).write(0);
    }
    loop {}
}
