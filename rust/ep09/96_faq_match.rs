use std::fs;

fn main() {
    match fs::write("/no/such/dir/a.txt", "data") {
        Ok(()) => println!("存檔成功"),
        Err(e) => println!("存檔失敗：{e}"),
    }
}
