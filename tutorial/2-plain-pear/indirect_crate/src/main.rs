fn f3(x: u32) -> u32 {
    x ^ 1
}

// Calls `g` indirectly: nothing in this body names the function being called.
fn f1(a: u32, b: u32, g: fn(u32) -> u32) -> u32 {
    let c = a & b;
    g(c)
}

fn f2(flag: bool) -> u32 {
    if flag {
        1
    } else {
        0
    }
}

#[pear::analysis_entry]
fn main() {
    // `f3` is turned into a function pointer here, but called inside `f1`.
    let x = f1(3, 4, f3);
    let y = f2(x > 10);
    let _total = x | y;
}
