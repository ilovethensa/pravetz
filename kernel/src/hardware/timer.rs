//! Timer Utilities
use core::sync::atomic::{AtomicU64, Ordering};

use x86_64::structures::idt::InterruptStackFrame;

use crate::drivers::apic::{self, registers::APICRegisters};

pub static TICKS: AtomicU64 = AtomicU64::new(0);

/// Initialize the timer
///
/// # Safety
/// This function directly writes to memory-mapped Local APIC registers.
///
/// # Arguments
/// * `local_apic_ptr` - A pointer to the Local APIC registers
pub unsafe fn init(local_apic_ptr: *mut u32) {
    // 1. Enable the APIC and set Spurious Interrupt Vector to 0xFF
    // Bit 8 = Enable, Vector = 0xFF
    let svr = local_apic_ptr.offset(APICRegisters::Svr as isize / 4);
    svr.write_volatile(0x1FF);

    // 2. Configure the Timer LVT entry
    // Vector 0x20, Periodic Mode (Bit 17)
    let lvt_timer = local_apic_ptr.offset(APICRegisters::LvtT as isize / 4);
    let periodic_bit: u32 = 1 << 17;
    lvt_timer.write_volatile(0x20 | periodic_bit);

    // 3. Set Divide Configuration Register (Divide by 16)
    let tdcr = local_apic_ptr.offset(APICRegisters::Tdcr as isize / 4);
    tdcr.write_volatile(0x3);

    // 4. Set Initial Count (Start the timer)
    let ticr = local_apic_ptr.offset(APICRegisters::Ticr as isize / 4);
    ticr.write_volatile(1_000_000);
}

/// Timer interrupt handler
///
/// Increments the tick count
pub extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    TICKS.fetch_add(1, Ordering::Relaxed);
    // Toggle cursor every 30 ticks (~0.5 second at 60Hz)
    if TICKS.load(Ordering::Relaxed) % 30 == 0 {
        crate::drivers::graphics::framebuffer::toggle_cursor();
    }
    apic::end_interrupt();
}

/// Get the current tick count
///
/// returns the value of the tick count since boot
#[inline]
pub fn get_ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}
