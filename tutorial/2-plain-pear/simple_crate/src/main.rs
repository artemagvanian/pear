fn f3(x: u32) -> u32 {
    x ^ 1
}

fn f1(a: u32, b: u32) -> u32 {
    let c = a & b;
    f3(c)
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
    let x = f1(3, 4);
    let y = f2(x > 10);
    let _total = x | y;
}
