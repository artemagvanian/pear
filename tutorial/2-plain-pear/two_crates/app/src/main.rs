// Crosses the crate boundary.
fn a1(x: u32) -> u32 {
    helper::h1(x)
}

fn a2(x: u32) -> u32 {
    x & 7
}

#[pear::analysis_entry]
fn main() {
    let p = a1(3);
    let q = a2(p);
    let _r = p | q;
}
