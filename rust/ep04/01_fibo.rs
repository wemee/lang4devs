fn fibo(n: i8) -> i8 {
    if n < 2 { return n; }
    fibo(n - 1) + fibo(n - 2)
}

fn main() {
    println!("{}", fibo(13));
}
