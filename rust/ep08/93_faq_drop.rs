struct Data;

impl Drop for Data {
    fn drop(&mut self) {
        println!("釋放");
    }
}

fn make() -> Data {
    let d = Data;
    println!("make 結束");
    d
}

fn main() {
    let _d = make();
    println!("main 結束");
}
