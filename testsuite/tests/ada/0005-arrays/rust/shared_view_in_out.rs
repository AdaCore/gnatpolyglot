use test::test as pkg;

fn main() {
    let records = pkg::my_int_arr_func();
    let mut elem = records.get(1).unwrap();
    pkg::bump(1, &mut elem);
}
