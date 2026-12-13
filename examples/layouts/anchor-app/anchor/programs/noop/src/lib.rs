// Accept any instruction without reading accounts or changing state.
#[no_mangle]
pub extern "C" fn entrypoint(_input: *mut u8) -> u64 {
    0
}
