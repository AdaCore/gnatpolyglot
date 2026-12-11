use test::test as pkg;

fn main() {
    let parent = pkg::init_pair(1, 2);
    let mut child = parent.get_v_1();
    pkg::bump(3, &mut child);
}
