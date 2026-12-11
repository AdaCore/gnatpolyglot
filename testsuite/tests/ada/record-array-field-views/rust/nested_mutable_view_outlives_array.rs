use test::test as pkg;

fn main() {
    let mut records = test::ada::arrays::PolyglotArray::<pkg::Nested>::new(1, 1);
    records.set(1, pkg::Nested::new(&pkg::init_pair(1, 2)));
    let mut elem = records.get_mut(1).unwrap();
    let mut pair = elem.get_pair_mut();
    let mut child = pair.get_v_1_mut();
    drop(records);
    child.set_v(3);
}
