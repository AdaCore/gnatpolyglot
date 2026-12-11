use test::test as pkg;

fn main() {
    let mut parent = pkg::init_pair(1, 2);
    // Each mutable field view borrows the whole parent. Even distinct fields
    // must be updated sequentially with this API.
    let mut first = parent.get_v_1_mut();
    let mut second = parent.get_v_2_mut();
    first.set_v(3);
    second.set_v(4);
}
