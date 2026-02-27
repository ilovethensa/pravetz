//! I/O APIC (Advanced Programmable Interrupt Controller) module
use super::map_apic;
use x86_64::structures::paging::{FrameAllocator, Mapper, Size4KiB};

pub unsafe fn init(
    ioapic_address: usize,
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) {
    let virt_addr = map_apic(ioapic_address as u64, mapper, frame_allocator);
    let ioapic_pointer = virt_addr.as_mut_ptr::<u32>();

    ioapic_pointer.offset(0).write_volatile(0x12);

    // FIX: Mask the interrupt by setting Bit 16 (0x10000)
    // This prevents the interrupt from firing until we have a handler.
    ioapic_pointer.offset(4).write_volatile(
        0x10000 | crate::interrupts::interrupts::InterruptIndex::Keyboard as u8 as u32,
    );
}
