use test::test as pkg;

fn main() {
    let mut records = pkg::my_int_arr_func();
    let mut first = records.iter_mut().next().unwrap();
    drop(records);
    first.set_i(3);
}
