pub fn h1(x: u32) -> u32 {
    let y = x | 1;
    h2(y)
}

fn h2(x: u32) -> u32 {
    x ^ 2
}
