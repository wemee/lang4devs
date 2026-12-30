fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let x = String::from("hello");
    let r;
    {
        let y = String::from("foo");
        r = longer(&x, &y);
    }
    println!("{r}");
}
