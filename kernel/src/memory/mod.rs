use bootloader_api::BootInfo;
use bootloader_api::info::MemoryRegions;
use bootloader_api::info::{MemoryRegion, MemoryRegionKind};
use x86_64::VirtAddr;
use x86_64::structures::paging::{Mapper, Size4KiB};
pub mod allocator;
pub mod paging;

/// A simple wrapper around spin::Mutex to provide a locked value.
pub struct Locked<A> {
    inner: spin::Mutex<A>,
}

impl<A> Locked<A> {
    /// Create a new Locked instance.
    pub const fn new(inner: A) -> Self {
        Locked {
            inner: spin::Mutex::new(inner),
        }
    }

    /// Lock the value and return a MutexGuard.
    pub fn lock(&self) -> spin::MutexGuard<A> {
        self.inner.lock()
    }
}

type Type = paging::BootInfoFrameAllocator;

pub fn init(
    memory_regions: &'static MemoryRegions,
    physical_memory_offset: u64,
) -> (impl Mapper<Size4KiB>, Type) {
    // Convert the raw offset to VirtAddr
    let physical_memory_offset = VirtAddr::new(physical_memory_offset);

    // Initialize paging
    let mut mapper = paging::init(physical_memory_offset);

    // Initialize frame allocator using the passed memory_regions
    let mut allocator = paging::BootInfoFrameAllocator::new(memory_regions);

    // Init heap
    allocator::init_heap(&mut mapper, &mut allocator).expect("heap initialization failed");
    (mapper, allocator)
}
