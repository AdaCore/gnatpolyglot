use test::test as pkg;

fn main() {
    let parent = pkg::Nested::new(&pkg::init_pair(1, 2));
    let child = parent.get_contents().get_v_1();
    drop(parent);
    println!("{}", child.get_v());
}
