fn buy(money: u32, price: u32) -> u32 {
    money - price
}

fn main() {
    let left = buy(100, 150);
    println!("剩下 {left} 元");
}
