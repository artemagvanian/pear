use helper::my_print;

// Crosses the crate boundary.
fn a1(x: u32) -> u32 {
    helper::h1(x)
}

// Calls `g` indirectly.
fn a2(x: u32, g: fn(u32) -> u32) -> u32 {
    my_print(x);
    g(x)
}

// Only ever reached through the pointer passed to `a2`.
fn a3(x: u32) -> u32 {
    my_print(x);
    x & 7
}

#[pear::analysis_entry]
fn main() {
    let p = a1(3);
    let q = a2(p, a3);
    let _r = p | q;
}
