use test::test as pkg;

fn main() {
    let records = pkg::my_int_arr_func();
    let first = records.iter().next().unwrap();
    drop(records);
    drop(first);
}
