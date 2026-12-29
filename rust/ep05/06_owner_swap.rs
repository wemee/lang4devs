fn main() {
    let mut n = 3;
    let c = &mut n;
    *c = 4;
    println!("{n}");
}
