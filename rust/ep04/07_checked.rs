fn main() {
    let money: u32 = 100;
    let price: u32 = 150;

    match money.checked_sub(price) {
        Some(left) => println!("剩下 {left} 元"),
        None => println!("錢不夠"),
    }
}
