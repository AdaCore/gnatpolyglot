use test::test as pkg;

fn main() {
    let mut parent = pkg::Nested::new(&pkg::init_pair(1, 2));
    let mut pair = parent.get_contents_mut();
    let mut child = pair.get_v_1_mut();
    drop(pair);
    child.set_v(3);
}
