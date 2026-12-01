use test::test as pkg;

fn main() {
    let holder = pkg::Holder::new(&pkg::Child::new(
        1,
        &pkg::Value::new(2),
        &pkg::Value::new(3),
        &pkg::Value::new(4),
    ));
    let mut child = holder.get_contents();
    // Child's mutable accessor hides Root's shared getter with the same name.
    let _ = child.get_part_mut();
}
