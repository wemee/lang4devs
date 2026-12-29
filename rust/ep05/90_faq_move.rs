fn moved(size: usize) -> bool {
    let mut v = vec![1; size]; // 剛好裝滿，再加一個就要換大的
    let _other = vec![9; size]; // 後面有別人佔著
    let before = v.as_ptr();
    v.push(4);
    before != v.as_ptr()
}

fn main() {
    println!("3 個，搬家了嗎：{}", moved(3));
    println!("1000 個，搬家了嗎：{}", moved(1000));
}
