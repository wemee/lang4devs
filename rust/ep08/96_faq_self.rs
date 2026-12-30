struct Conf {
    name: String,
}

impl Conf {
    fn get(&self, _key: &str) -> &str {
        &self.name
    }
}

fn main() {
    let conf = Conf { name: String::from("foo") };
    println!("{}", conf.get("name"));
}
