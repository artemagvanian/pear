fn my_print(_x: u32) {}

fn f3(x: u32) -> u32 {
    my_print(x);
    x ^ 1
}

fn f1(a: u32, b: u32) -> u32 {
    let c = a & b;
    my_print(c);
    f3(c)
}

fn f2(flag: bool) -> u32 {
    if flag {
        1
    } else {
        0
    }
}

// Never called, so its call to `my_print` must not be counted.
#[allow(dead_code)]
fn unused(x: u32) {
    my_print(x);
}

#[pear::analysis_entry]
fn main() {
    let x = f1(3, 4);
    let y = f2(x > 10);
    my_print(x);
    my_print(y);
    let _total = x | y;
}
