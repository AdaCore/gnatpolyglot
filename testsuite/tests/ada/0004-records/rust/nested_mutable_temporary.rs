use test::test as pkg;

fn main() {
    let mut parent = pkg::Nested::new(&pkg::init_pair(1, 2));
    let mut child = parent.get_contents_mut().get_v_1_mut();
    child.set_v(3);
}
