use test::ada::arrays::PolyglotArray;
use test::test as pkg;
use test::ClassView;

// An inherited field getter preserves the owner's lifetime independently of this borrow.
fn item<'a>(child: &ClassView<'a, pkg::Child>) -> ClassView<'a, pkg::Value> {
    child.get_item()
}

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
    // Other inherited mutable methods and field accessors remain available.
    child.set_a(8);
    child.get_item_mut().set_v(10);
    child.get_part_mut().set_v(9);
    let a = child.get_a();
    let item_value = child.get_item().get_v();
    let part = child.get_part().get_v();
    let parent_part = child.get_part_mut_mut().get_v();
    println!("child = {}, {}, {}, {}", a, item_value, part, parent_part);

    let mut readers = PolyglotArray::<pkg::Reader>::new(1, 1);
    readers.set(
        1,
        pkg::Reader::new(4, &pkg::Value::new(5), &pkg::Value::new(6)),
    );
    // A shared child method also hides the parent's synthetic mutable accessor.
    let value: i32 = readers.get_mut(1).unwrap().get_a_mut();
    println!("reader = {}", value);

    let holder = pkg::Holder::new(&pkg::Child::new(
        5,
        &pkg::Value::new(6),
        &pkg::Value::new(7),
        &pkg::Value::new(8),
    ));
    let view = holder.get_contents();
    let value = item(&view);
    drop(view);
    println!("inherited shared field = {}", value.get_v());
    let value = holder.get_contents().get_item();
    println!("chained inherited field = {}", value.get_v());
}
