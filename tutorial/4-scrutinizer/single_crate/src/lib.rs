extern "C" {
    // No body: whatever is passed here leaves the program.
    fn send(x: u32);
}

fn mix(a: u32, b: u32) -> u32 {
    a ^ b
}

// `secret` is used, but only `public` is sent.
#[pear::scrutinizer_pure]
pub fn keeps(secret: u32, public: u32) -> u32 {
    unsafe { send(public) };
    mix(secret, public)
}

// `secret` is sent, after passing through `mix`.
#[pear::scrutinizer_impure]
pub fn leaks(secret: u32, public: u32) -> u32 {
    let m = mix(secret, public);
    unsafe { send(m) };
    m
}

// `secret` is sent, after being written through a reference.
#[pear::scrutinizer_impure]
pub fn leaks_by_reference(secret: u32, public: u32) {
    let mut slot = public;
    let r = &mut slot;
    *r = secret;
    unsafe { send(slot) };
}
