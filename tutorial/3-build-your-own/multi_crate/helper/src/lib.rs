pub fn my_print(_x: u32) {}

pub fn h1(x: u32) -> u32 {
    let y = x | 1;
    my_print(y);
    h2(y)
}

fn h2(x: u32) -> u32 {
    my_print(x);
    x ^ 2
}

// Never called, so its call to `my_print` must not be counted.
pub fn unused(x: u32) {
    my_print(x);
}
