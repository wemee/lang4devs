fn first<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

fn main() {
    let x = String::from("hello");
    let r;
    {
        let y = String::from("foo");
        r = first(&x, &y);
    }
    println!("{r}");
}
