//! Keyboard Utilities

use core::{
    pin::Pin,
    task::{Context, Poll},
    sync::atomic::AtomicBool,
};

use crate::drivers::apic;
use crate::log;
use conquer_once::spin::OnceCell;
use crossbeam_queue::ArrayQueue;
use futures_util::{
    stream::{Stream, StreamExt},
    task::AtomicWaker,
};
use pc_keyboard::{DecodedKey, HandleControl, Keyboard, ScancodeSet1, layouts};
use x86_64::structures::idt::InterruptStackFrame;

static SCANCODE_QUEUE: OnceCell<ArrayQueue<u8>> = OnceCell::uninit();
static WAKER: AtomicWaker = AtomicWaker::new();
static KEYBOARD_WAKE_FLAG: AtomicBool = AtomicBool::new(false);

pub fn init() {
    SCANCODE_QUEUE
        .try_init_once(|| ArrayQueue::new(100))
        .expect("keyboard::init should only be called once");

    enable_keyboard();
}

fn enable_keyboard() {
    use x86_64::instructions::port::Port;

    unsafe {
        let mut command_port = Port::new(0x64);
        let mut data_port = Port::new(0x60);

        // Wait for input buffer to be empty
        while read_status() & 0x02 != 0 {}

        // Read current controller configuration
        command_port.write(0x20u8);
        let config: u8 = data_port.read();

        // Enable keyboard interrupt (bit 0) and keyboard (bit 4)
        let new_config = config | 0x01 | 0x10;

        // Wait for input buffer to be empty
        while read_status() & 0x02 != 0 {}

        // Write new configuration
        command_port.write(0x60u8);
        data_port.write(new_config);

        // Wait for input buffer to be empty
        while read_status() & 0x02 != 0 {}

        // Enable keyboard
        command_port.write(0xAEu8);

        // Drain any pending keyboard data
        while read_status() & 0x01 != 0 {
            let _ = data_port.read();
        }
    }
}

fn read_status() -> u8 {
    use x86_64::instructions::port::Port;
    unsafe { Port::new(0x64).read() }
}

/// Called by the keyboard interrupt handler (must not block or allocate)
///
/// Adds a scancode to the scancode queue
///
/// # Arguments
/// * `scancode` - The scancode received from the keyboard
pub(crate) fn add_scancode(scancode: u8) {
    if let Ok(queue) = SCANCODE_QUEUE.try_get() {
        if queue.push(scancode).is_err() {
            log::warn!("scancode queue full; dropping keyboard input");
        } else {
            WAKER.wake();
            KEYBOARD_WAKE_FLAG.store(true, core::sync::atomic::Ordering::SeqCst);
        }
    } else {
        log::warn!("WARNING: scancode queue uninitialized");
    }
}

pub fn take_wake_flag() -> bool {
    KEYBOARD_WAKE_FLAG.swap(false, core::sync::atomic::Ordering::SeqCst)
}

/// A stream of scancodes
pub struct ScancodeStream {
    _private: (),
}

impl ScancodeStream {
    /// Create a new ScancodeStream (should only be called once)
    ///
    /// uses the existing scancode queue initialized by [`keyboard::init()`]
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

    /// Poll for the next scancode
    ///
    /// If the scancode queue is empty, the current task is registered to be
    /// woken up when a scancode is added to the queue.
    ///
    /// # Arguments
    /// * `cx` - The current task's context
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<u8>> {
        // try to get the scancode queue
        let queue = SCANCODE_QUEUE
            .try_get()
            .expect("scancode queue not initialized");

        // fast path
        if let Some(scancode) = queue.pop() {
            return Poll::Ready(Some(scancode));
        }

        // slow path
        WAKER.register(cx.waker());
        match queue.pop() {
            Some(scancode) => {
                WAKER.take();
                Poll::Ready(Some(scancode))
            }
            None => Poll::Pending,
        }
    }
}

/// Print keypresses to the log
///
/// This function acts as an example of how to use the [`ScancodeStream`] and
/// `pc_keyboard::Keyboard`.
///
/// # Example
/// ```no_run
/// let mut executor = executor::Executor::new();
/// executor.spawn(Task::new(keyboard::print_keypresses()));
/// executor.run();
/// ```
pub async fn print_keypresses() {
    let mut scancodes = ScancodeStream::new();
    let mut keyboard = Keyboard::new(
        ScancodeSet1::new(),
        layouts::Us104Key,
        HandleControl::Ignore,
    );

    while let Some(scancode) = scancodes.next().await {
        if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
            if let Some(key) = keyboard.process_keyevent(key_event) {
                match key {
                    DecodedKey::Unicode(character) => {
                        crate::print!("{}", character);
                    }
                    DecodedKey::RawKey(_) => {}
                }
            }
        }
    }
}

/// Keyboard interrupt handler
///
/// reads the scancode from the keyboard port and adds it to the scancode queue
///
/// # Arguments
/// * `_stack_frame` - The interrupt stack frame
pub extern "x86-interrupt" fn keyboard_handler(_stack_frame: InterruptStackFrame) {
    use x86_64::instructions::port::Port;

    let mut port = Port::new(0x60);

    let scancode: u8 = unsafe { port.read() };

    crate::hardware::keyboard::add_scancode(scancode);

    apic::end_interrupt();
}
