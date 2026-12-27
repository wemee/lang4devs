struct Data;

impl Drop for Data {
    fn drop(&mut self) {
        println!("釋放");
    }
}

fn look(_d: &Data) {
    println!("look");
}

fn take(_d: Data) {
    println!("take");
}

fn main() {
    let a = Data;
    look(&a);
    look(&a);
    take(a);
    println!("main 結束前");
}
