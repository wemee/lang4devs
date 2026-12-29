fn inc(x: &mut i32) {
    *x += 1;
}

fn main() {
    let mut n = 0;
    let r = &mut n;
    inc(r);
    inc(r);
    println!("{n}");
}
