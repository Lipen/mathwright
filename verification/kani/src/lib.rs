//! Bounded Kani proofs for unsafe FFI limit field probing.

#[path = "../../../crates/mathwright-ffi/src/limit_probe.rs"]
mod limit_probe;

#[cfg(kani)]
mod kani_proofs {
    use super::limit_probe::{read_limit_u64, write_limit_u64};

    #[kani::proof]
    fn limit_field_helpers_stay_within_struct() {
        let offset: usize = kani::any();
        let struct_size: usize = kani::any();
        let value: u64 = kani::any();
        let mut buffer = [0u8; 136];
        kani::assume(struct_size <= buffer.len());
        let _ = read_limit_u64(buffer.as_ptr(), offset, struct_size);
        if offset.checked_add(8).is_some_and(|end| end <= struct_size) {
            write_limit_u64(buffer.as_mut_ptr(), offset, value);
            assert_eq!(
                read_limit_u64(buffer.as_ptr(), offset, struct_size),
                Some(value)
            );
        }
    }
}
