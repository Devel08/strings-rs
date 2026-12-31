use std::env;

pub const TESTS_BINARY: &str = env!("CARGO_BIN_EXE_strings-rs");

#[ctor::ctor(unsafe)]
fn init() {
    // SAFETY: runs before the test harness starts any threads.
    unsafe {
        std::env::set_var("UUTESTS_BINARY_PATH", TESTS_BINARY);
    }
}

#[path = "by-util/test_strings.rs"]
mod test_strings;
