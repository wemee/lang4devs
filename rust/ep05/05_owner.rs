fn main() {
    let mut n = 3;
    let c = &mut n;
    println!("{n}");
    *c = 4;
}
