/// Disables the legacy 8259 PIC
pub fn disable_pic() {
    use x86_64::instructions::port::Port;
    unsafe {
        // ICW1
        Port::new(0x20).write(0x11u8);
        Port::new(0xA0).write(0x11u8);
        // ICW2 (Remap)
        Port::new(0x21).write(0x20u8);
        Port::new(0xA1).write(0x28u8);
        // ICW3
        Port::new(0x21).write(0x04u8);
        Port::new(0xA1).write(0x02u8);
        // ICW4
        Port::new(0x21).write(0x01u8);
        Port::new(0xA1).write(0x01u8);
        // Mask all
        Port::new(0x21).write(0xFFu8);
        Port::new(0xA1).write(0xFFu8);
    }
}
