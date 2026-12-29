fn main() {
    let mut n = 3;
    let c = &mut n;
    let d = &mut n;
    *c = 4;
    *d = 5;
}
