//! Bounds-checked unaligned limit field probing shared with Kani proofs.

use std::ptr;

pub(crate) fn read_limit_u64(base: *const u8, offset: usize, struct_size: usize) -> Option<u64> {
    if offset.checked_add(8).is_some_and(|end| struct_size >= end) {
        Some(unsafe { ptr::read_unaligned(base.add(offset) as *const u64) })
    } else {
        None
    }
}

pub(crate) fn write_limit_u64(base: *mut u8, offset: usize, value: u64) {
    unsafe {
        ptr::write_unaligned(base.add(offset) as *mut u64, value);
    }
}
