use std::fs;

fn main() {
    fs::write("/no/such/dir/a.txt", "data").expect("存檔失敗");
    println!("存檔成功");
}
