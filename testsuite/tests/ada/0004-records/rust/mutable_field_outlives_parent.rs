use test::test as pkg;

fn main() {
    let mut parent = pkg::init_pair(1, 2);
    let mut child = parent.get_v_1_mut();
    drop(parent);
    child.set_v(3);
}
