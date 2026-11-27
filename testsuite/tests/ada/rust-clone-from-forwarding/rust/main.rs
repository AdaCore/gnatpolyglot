use test::ada::arrays::PolyglotArray;
use test::test as pkg;

fn main() {
    let mut counter = pkg::Counter::new(0);
    counter.clone_from(7);
    println!("owned = {}", counter.get_count());

    // The view must forward to Ada's method despite ManuallyDrop implementing Clone.
    let mut records = PolyglotArray::<pkg::Counter>::new(1, 1);
    let mut elem = records.get_mut(1).unwrap();
    elem.clone_from(8);
    println!("array element = {}", records.get(1).unwrap().get_count());
}
