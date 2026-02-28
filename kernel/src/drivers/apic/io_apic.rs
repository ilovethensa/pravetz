//! I/O APIC (Advanced Programmable Interrupt Controller) module
use super::map_apic;
use x86_64::structures::paging::{FrameAllocator, Mapper, Size4KiB};

const IOAPIC_REG_SELECT: isize = 0;
const IOAPIC_REG_WINDOW: isize = 4;

pub unsafe fn init(
    ioapic_address: usize,
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) {
    let virt_addr = map_apic(ioapic_address as u64, mapper, frame_allocator);
    let ioapic = virt_addr.as_mut_ptr::<u32>();

    let irq1_vector = crate::interrupts::interrupts::InterruptIndex::Keyboard as u32;

    let redirection_entry_low = irq1_vector
        | (1 << 8)  // delivery mode: fixed
        | (0 << 11) // destination mode: physical
        | (0 << 14) // trigger mode: edge
        | (0 << 15) // polarity: active high
        | (0 << 16); // masked: NO (0 = enabled)

    let redirection_entry_high = 0; // destination: CPU 0

    // Configure IRQ1 (keyboard) redirection entry
    // Redirection table starts at 0x10
    // Each entry is 2 registers: lower 32 bits, then upper 32 bits
    // IRQ1 = entry 1 = 0x10 + 1*2 = 0x12 (lower), 0x13 (upper)

    // Select and write lower 32 bits of IRQ1 entry
    // Select and write upper 32 bits of IRQ1 entry
    unsafe {
        ioapic.offset(IOAPIC_REG_SELECT).write_volatile(0x12);
        ioapic
            .offset(IOAPIC_REG_WINDOW)
            .write_volatile(redirection_entry_low);

        ioapic.offset(IOAPIC_REG_SELECT).write_volatile(0x13);
        ioapic
            .offset(IOAPIC_REG_WINDOW)
            .write_volatile(redirection_entry_high);
    }
}
