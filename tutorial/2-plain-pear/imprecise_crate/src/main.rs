fn f3(x: u32) -> u32 {
    x ^ 1
}

// Same signature as `f3`.
fn f4(x: u32) -> u32 {
    x ^ 2
}

// Calls `g` indirectly. The only pointer it ever receives is to `f3`.
fn f1(a: u32, b: u32, g: fn(u32) -> u32) -> u32 {
    let c = a & b;
    g(c)
}

// A separate branch: makes its own pointer, to `f4`, and calls through it.
// That pointer never leaves this function.
fn f2(x: u32) -> u32 {
    let h: fn(u32) -> u32 = f4;
    h(x)
}

#[pear::analysis_entry]
fn main() {
    let x = f1(3, 4, f3);
    let y = f2(x);
    let _total = x | y;
}
