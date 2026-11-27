use test::test as pkg;

fn main() {
    let records = pkg::my_int_arr_func();
    let first = records.get(1).unwrap();
    drop(records);
    drop(first);
}
