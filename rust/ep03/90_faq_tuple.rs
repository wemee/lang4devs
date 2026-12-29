fn show(p: (i32, i32)) {
    println!("{} {}", p.0, p.1);
}

fn main() {
    let a = (1, 2);
    show(a);
    show(a);
}
