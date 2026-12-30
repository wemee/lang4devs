fn main() {
    let name = "foo";
    println!("{}", std::any::type_name_of_val(name));
    println!("{name}");
}
