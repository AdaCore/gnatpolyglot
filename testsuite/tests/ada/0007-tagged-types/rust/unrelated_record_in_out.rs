use test::test as pkg;

fn main() {
    let mut record = pkg::Rec::new(1, 2);
    pkg::set_a(3, &mut record);
}
