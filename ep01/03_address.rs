fn main() {
    let a = vec![1, 2, 3];
    println!("a 的資料在 {:p}", a.as_ptr());
    let b = a;
    println!("b 的資料在 {:p}", b.as_ptr());
}
