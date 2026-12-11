use test::test as pkg;

fn main() {
    let mut parent = pkg::init_pair(1, 2);
    let mut first = parent.get_v_1_mut();
    let mut other = parent.get_v_1_mut();
    first.set_v(3);
    other.set_v(4);
}
