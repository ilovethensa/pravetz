use crate::interrupts::gdt;
use crate::println;
use lazy_static::lazy_static;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};
pub const PIC_1_OFFSET: u8 = 0x20;
use crate::hardware::timer::timer_handler;
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer = PIC_1_OFFSET,
    Keyboard,
}

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        unsafe {
            idt.double_fault
                .set_handler_fn(double_fault_handler)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        idt.general_protection_fault
            .set_handler_fn(general_protection_fault_handler);
        idt[InterruptIndex::Timer as u8].set_handler_fn(timer_handler);
        idt[InterruptIndex::Keyboard as u8]
            .set_handler_fn(crate::hardware::keyboard::keyboard_handler);

        idt
    };
}

pub fn init_idt() {
    IDT.load();
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: BREAKPOINT\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!("EXCEPTION: DOUBLE FAULT\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn general_protection_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    // The error code tells us the nature of the fault.
    // If the External Event bit (bit 0) is set, it was an interrupt.
    // If bits 3-15 are non-zero, they indicate the IDT index.
    let idt_index = (error_code >> 3) & 0xFF;

    panic!(
        "EXCEPTION: GENERAL PROTECTION FAULT\nError Code: {:#b}\nIDT Index: {} (Vector {:#x})\n{:#?}",
        error_code, idt_index, idt_index, stack_frame
    );
}
// Add this handler
extern "x86-interrupt" fn _nmi_handler(_stack_frame: InterruptStackFrame) {
    panic!("NMI HANDLER: Non-Maskable Interrupt occurred");
}
