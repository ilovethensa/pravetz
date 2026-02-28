//! Timer Utilities
use crate::drivers::apic::{self, registers::APICRegisters};
use core::sync::atomic::{AtomicU64, Ordering};
use x86_64::structures::idt::InterruptStackFrame;

pub static TICKS: AtomicU64 = AtomicU64::new(0);

/// Initialize the timer
pub unsafe fn init(local_apic_ptr: *mut u32) {
    // 1. Enable the APIC and set Spurious Interrupt Vector to 0xFF
    // 2. Configure the Timer LVT entry (Vector 0x20, Periodic Mode)
    // 3. Set Divide Configuration Register (Divide by 16)
    // 4. Set Initial Count (Start the timer)
    unsafe {
        let svr = local_apic_ptr.offset(APICRegisters::Svr as isize / 4);
        svr.write_volatile(0x1FF);

        let lvt_timer = local_apic_ptr.offset(APICRegisters::LvtT as isize / 4);
        let periodic_bit: u32 = 1 << 17;
        lvt_timer.write_volatile(0x20 | periodic_bit);

        let tdcr = local_apic_ptr.offset(APICRegisters::Tdcr as isize / 4);
        tdcr.write_volatile(0x3);

        let ticr = local_apic_ptr.offset(APICRegisters::Ticr as isize / 4);
        ticr.write_volatile(1_000_000);
    }
}

/// Timer interrupt handler
pub extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    let current_tick = TICKS.fetch_add(1, Ordering::Relaxed);

    // Toggle cursor every ~0.5 sec (adjust divisor based on your timer frequency)
    if current_tick % 20 == 0 {
        crate::drivers::graphics::framebuffer::toggle_cursor();
    }

    // Update Header Stats every 1 second (assuming ~100Hz timer, use 100. If 1000Hz, use 1000)
    // Let's assume 100 ticks per second for this example.
    if current_tick % 100 == 0 {
        crate::drivers::graphics::framebuffer::update_header_uptime(current_tick);
    }

    apic::end_interrupt();
}

#[inline]
pub fn get_ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}
