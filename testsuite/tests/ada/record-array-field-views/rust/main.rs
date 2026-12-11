use test::test as pkg;

fn main() {
    let mut nested = pkg::Nested::new(&pkg::init_pair(1, 2));
    let mut pair = nested.get_pair_mut();
    let mut value = pair.get_v_1_mut();
    pkg::bump(7, &mut value);
    println!("nested.pair.v_1.v = {}", nested.get_pair().get_v_1().get_v());

    let mut records = test::ada::arrays::PolyglotArray::<pkg::Nested>::new(1, 1);
    records.set(1, nested);
    let value = records.get(1).unwrap().get_pair().get_v_1();
    println!("records[1].pair.v_1.v = {}", value.get_v());
    let mut elem = records.get_mut(1).unwrap();
    let mut pair = elem.get_pair_mut();
    let mut value = pair.get_v_1_mut();
    pkg::bump(3, &mut value);
    println!("read_v_1(1, records) = {}", pkg::read_v_1(1, &records));
}
