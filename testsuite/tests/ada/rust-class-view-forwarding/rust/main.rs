use test::ada::arrays::PolyglotArray;
use test::test as pkg;

fn main() {
    let mut children = PolyglotArray::<pkg::Child>::new(1, 1);
    children.set(
        1,
        pkg::Child::new(
            1,
            &pkg::Value::new(2),
            &pkg::Value::new(3),
            &pkg::Value::new(4),
        ),
    );
    let mut child = children.get_mut(1).unwrap();
    // The child's declared method hides the parent's synthetic get_a_mut accessor.
    child.get_a_mut(7);
    // Other inherited mutable methods remain available.
    child.set_a(8);
    let a = child.get_a();
    println!("child.a = {}", a);

    let mut readers = PolyglotArray::<pkg::Reader>::new(1, 1);
    readers.set(
        1,
        pkg::Reader::new(4, &pkg::Value::new(5), &pkg::Value::new(6)),
    );
    // A shared child method also hides the parent's synthetic mutable accessor.
    let value: i32 = readers.get_mut(1).unwrap().get_a_mut();
    println!("reader = {}", value);

}
