fn main() {
    let (mut n, mut m) = (1, 2);

    let p = &n; // const int * const p
    println!("{p}");

    let mut p = &n; // const int *p
    println!("{p}");
    p = &m;
    println!("{p}");

    let p = &mut n; // int * const p
    *p = 10;
    println!("{p}");

    let mut p = &mut n; // int *p
    *p = 20;
    p = &mut m;
    *p = 30;
    println!("{n} {m}");
}
