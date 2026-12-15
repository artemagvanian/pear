fn my_print(_x: u32) {}

fn f3(v: u32) -> u32 {
    my_print(v);
    v ^ 1
}

fn f1(a: u32, b: u32) -> u32 {
    my_print(b);
    f3(a)
}

fn f2(v: u32) {
    my_print(v);
}

#[pear::analysis_entry]
fn main() {
    let x = 10;
    let y = 20;
    my_print(x);
    my_print(y);
    let z = f1(x, y);
    f2(y);
    my_print(z);
}
