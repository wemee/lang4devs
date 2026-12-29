fn main() {
    let big: i32 = 144;
    println!("{}", big as i8);
    println!("{:?}", i8::try_from(big));
}
