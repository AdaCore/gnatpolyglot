use test::test as pkg;

fn main() {
    let mut records = pkg::my_int_arr_func();
    let mut first = records.get_mut(1).unwrap();
    let mut other = records.get_mut(1).unwrap();
    first.set_i(2);
    other.set_i(3);
}
