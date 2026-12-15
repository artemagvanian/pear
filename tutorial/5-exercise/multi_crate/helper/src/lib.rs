pub fn my_print(_x: u32) {}

pub fn h1(v: u32, w: u32) -> u32 {
    my_print(w);
    h2(v)
}

fn h2(v: u32) -> u32 {
    my_print(v);
    v ^ 2
}
