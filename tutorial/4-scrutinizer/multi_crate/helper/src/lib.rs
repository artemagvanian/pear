extern "C" {
    // No body: whatever is passed here leaves the program.
    fn send(x: u32);
}

// Sends its argument.
pub fn log(x: u32) {
    unsafe { send(x) };
}

// Uses `x`, but sends only `tag`.
pub fn combine(x: u32, tag: u32) -> u32 {
    log(tag);
    x ^ tag
}
