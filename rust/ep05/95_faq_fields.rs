fn main() {
    let mut p = (1, 2);
    let x = &mut p.0;
    let y = &mut p.1;
    *x += 10;
    *y += 10;
    println!("{p:?}");
}
