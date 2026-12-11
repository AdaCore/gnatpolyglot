use test::test as pkg;

fn main() {
    let mut p = pkg::init_pair(3, 4);
    p.print();

    println!("p.v_1.v = {}", p.get_v_1().get_v());

    // Mutable field views borrow the parent and update its embedded fields in place.
    let mut view1 = p.get_v_1_mut();
    view1.set_v(5);
    let mut view2 = p.get_v_2_mut();
    view2.set_v(6);
    p.print();

    // Direct field replacement via set_v_1 / set_v_2
    p.set_v_1(&pkg::Value::new(7));
    p.set_v_2(&pkg::Value::new(8));
    p.print();

    let v4 = pkg::Value::new(4);
    let v2 = pkg::Value::new(2);
    let ctor = pkg::Pair::new(&v4, &v2);
    ctor.print();

    let mut bis = pkg::init_pair_1(5, 6);
    bis.print();
    bis.print_bis();
    let mut bv1 = bis.get_v_1_mut();
    bv1.set_v(2);
    let mut bv2 = bis.get_v_2_mut();
    bv2.set_v(4);
    bis.print_bis();
    bis.print();

    // A scalar field getter returns a copy; the `_mut` accessor hands out a real &mut
    // reference into the object, so writing through it mutates the field in place.
    let mut v = pkg::Value::new(10);
    println!("v = {}", v.get_v());
    *v.get_v_mut() = 20;
    println!("v = {}", v.get_v());

    let mut nested = pkg::Nested::new(&pkg::init_pair(1, 2));
    let pair = nested.get_contents();
    let first = pair.get_v_1();
    let second = pair.get_v_2();
    drop(pair);
    println!("nested.contents = ({}, {})", first.get_v(), second.get_v());
    let first = nested.get_contents().get_v_1();
    println!("chained shared field = {}", first.get_v());
    let mut pair = nested.get_contents_mut();
    let mut value = pair.get_v_1_mut();
    value.set_v(8);
    println!("nested.contents.v_1.v = {}", nested.get_contents().get_v_1().get_v());

    // A cloned field owns an independent record.
    let mut copy = (*nested.get_contents().get_v_1()).clone();
    copy.set_v(99);
    println!("copy.v = {}", copy.get_v());
    println!("nested.contents.v_1.v = {}", nested.get_contents().get_v_1().get_v());
}
