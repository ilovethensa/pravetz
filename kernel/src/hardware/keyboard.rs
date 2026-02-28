//! Keyboard Utilities

use crate::drivers::apic;
use crate::log;
use conquer_once::spin::OnceCell;
use core::{
    pin::Pin,
    sync::atomic::{AtomicBool, Ordering},
    task::{Context, Poll},
};
use crossbeam_queue::ArrayQueue;
use futures_util::{
    stream::{Stream, StreamExt},
    task::AtomicWaker,
};
use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1};
use spin::Mutex;
use x86_64::structures::idt::InterruptStackFrame;

static SCANCODE_QUEUE: OnceCell<ArrayQueue<u8>> = OnceCell::uninit();
static WAKER: AtomicWaker = AtomicWaker::new();
static KEYBOARD_WAKE_FLAG: AtomicBool = AtomicBool::new(false);

// Global keyboard state to persist modifier keys (Shift, Caps, etc.)
static KEYBOARD_STATE: Mutex<Keyboard<layouts::Us104Key, ScancodeSet1>> =
    Mutex::new(Keyboard::new(
        ScancodeSet1::new(),
        layouts::Us104Key,
        HandleControl::Ignore,
    ));

pub fn init() {
    SCANCODE_QUEUE
        .try_init_once(|| ArrayQueue::new(256))
        .expect("keyboard::init should only be called once");

    enable_keyboard();
}

fn enable_keyboard() {
    use x86_64::instructions::port::Port;
    unsafe {
        let mut command_port = Port::new(0x64);
        let mut data_port = Port::new(0x60);

        // Read current keyboard controller configuration
        while read_status() & 0x02 != 0 {}
        command_port.write(0x20u8);
        let config: u8 = data_port.read();

        // Enable translation (bit 6) and keyboard (bits 0, 4)
        let new_config = (config & 0xBF) | 0x01 | 0x10 | 0x40;

        while read_status() & 0x02 != 0 {}
        command_port.write(0x60u8);
        data_port.write(new_config);

        // Enable keyboard
        while read_status() & 0x02 != 0 {}
        command_port.write(0xAEu8);

        // Drain any buffered scancodes
        for _ in 0..32 {
            while read_status() & 0x01 != 0 {
                let _ = data_port.read();
            }
        }
    }

    let mut keyboard = KEYBOARD_STATE.lock();
    *keyboard = Keyboard::new(
        ScancodeSet1::new(),
        layouts::Us104Key,
        HandleControl::Ignore,
    );
}

fn read_status() -> u8 {
    use x86_64::instructions::port::Port;
    unsafe { Port::new(0x64).read() }
}

/// Called by the keyboard interrupt handler
pub(crate) fn add_scancode(scancode: u8) {
    if let Ok(queue) = SCANCODE_QUEUE.try_get() {
        if queue.push(scancode).is_err() {
            log::warn!("scancode queue full; dropping keyboard input");
        } else {
            WAKER.wake();
            KEYBOARD_WAKE_FLAG.store(true, Ordering::SeqCst);
        }
    } else {
        log::warn!("WARNING: scancode queue uninitialized");
    }
}

/// Used by the executor to check for keyboard activity
pub fn take_wake_flag() -> bool {
    KEYBOARD_WAKE_FLAG.swap(false, Ordering::SeqCst)
}

pub struct ScancodeStream {
    _private: (),
}

impl ScancodeStream {
    pub fn new() -> Self {
        assert!(
            SCANCODE_QUEUE.try_get().is_ok(),
            "keyboard::init() must be called first"
        );
        ScancodeStream { _private: () }
    }
}

impl Stream for ScancodeStream {
    type Item = u8;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<u8>> {
        let queue = SCANCODE_QUEUE
            .try_get()
            .expect("scancode queue not initialized");

        WAKER.register(cx.waker());

        if let Some(scancode) = queue.pop() {
            WAKER.take();
            return Poll::Ready(Some(scancode));
        }

        Poll::Pending
    }
}

/// Decodes a scancode using the global keyboard state
pub fn decode_scancode(scancode: u8) -> Option<DecodedKey> {
    let mut keyboard = KEYBOARD_STATE.lock();
    if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
        return keyboard.process_keyevent(key_event);
    }
    None
}

/// Keyboard interrupt handler
pub extern "x86-interrupt" fn keyboard_handler(_stack_frame: InterruptStackFrame) {
    use x86_64::instructions::port::Port;
    let mut port = Port::new(0x60);
    let scancode: u8 = unsafe { port.read() };

    crate::hardware::keyboard::add_scancode(scancode);
    apic::end_interrupt();
}
