use std::fs;

fn main() -> Result<(), std::io::Error> {
    fs::write("/no/such/dir/a.txt", "data")?;
    println!("存檔成功");
    Ok(())
}
