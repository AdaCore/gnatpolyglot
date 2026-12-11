use test::test as pkg;

fn main() {
    let records = pkg::my_int_arr_func();
    let mut first = records.get(1).unwrap();
    *first.get_i_mut() = 7;
}
