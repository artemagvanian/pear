use helper::my_print;

// Crosses the crate boundary.
fn a1(v: u32, w: u32) -> u32 {
    helper::h1(v, w)
}

// Calls `g` indirectly.
fn a2(v: u32, g: fn(u32) -> u32) -> u32 {
    g(v)
}

fn a3(v: u32) -> u32 {
    my_print(v);
    v & 7
}

fn a4(v: u32) {
    my_print(v);
}

#[pear::analysis_entry]
fn main() {
    let x = 10;
    let y = 20;
    let p = a1(x, y);
    let _q = a2(x, a3);
    a4(y);
    my_print(p);
}
