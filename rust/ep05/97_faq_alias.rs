fn add_twice(dst: &mut i32, src: &i32) {
    *dst += *src;
    *dst += *src;
}

fn main() {
    let mut a = 1;
    add_twice(&mut a, &a);
    println!("{a}");
}
