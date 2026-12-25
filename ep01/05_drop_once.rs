struct Data;

impl Drop for Data {
    fn drop(&mut self) {
        println!("釋放");
    }
}

fn main() {
    let a = Data;
    let b = a;
    println!("main 結束前");
}
