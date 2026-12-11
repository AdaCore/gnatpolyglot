use test::test as pkg;

fn main() {
    let mut parent = pkg::init_pair(1, 2);
    let child = parent.get_v_1();
    parent.set_v_1(&pkg::Value::new(3));
    println!("{}", child.get_v());
}
