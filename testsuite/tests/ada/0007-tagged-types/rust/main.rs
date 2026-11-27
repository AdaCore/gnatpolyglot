use test::test as pkg;

fn main() {
    let root = pkg::Root::new(1, 2);
    let recr = pkg::Rec::new(1, 2);
    root.p1();

    let mut child = pkg::Child::new(3, 4, 5);
    let recc = pkg::Rec::new(3, 4);
    child.p1();

    root.p2(&recr);
    child.p2(&recc);

    let other = pkg::OtherChild::new(3, 4, 5);
    other.p1();

    // Deref coercion: &Child / &OtherChild coerce to &Root for classwide dispatch
    pkg::p_root(&root);
    pkg::p_root(&child);
    pkg::p_root(&other);

    pkg::set_a(8, &mut child);
    println!("child.a = {}", child.get_a());
    let mut children = test::ada::arrays::PolyglotArray::<pkg::Child>::new(1, 1);
    children.set(1, child);
    pkg::set_a(9, &mut children.get_mut(1).unwrap());
    println!("children[1].a = {}", children.get(1).unwrap().get_a());

    let priv_root = test::r#priv::PrivRoot::new_default();
    priv_root.foo();

    let publ = test::publ::Publ::new(1, 3);
    publ.foo();
}
