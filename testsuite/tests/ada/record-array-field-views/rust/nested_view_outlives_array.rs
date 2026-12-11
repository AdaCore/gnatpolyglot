use test::test as pkg;

fn main() {
    let mut records = test::ada::arrays::PolyglotArray::<pkg::Nested>::new(1, 1);
    records.set(1, pkg::Nested::new(&pkg::init_pair(1, 2)));
    let child = records.get(1).unwrap().get_pair().get_v_1();
    drop(records);
    println!("{}", child.get_v());
}
