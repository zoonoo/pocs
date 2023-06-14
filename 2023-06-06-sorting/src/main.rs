mod sorting;

fn main() {
    let mut data: [u64; 3] = [3, 2, 1];
    sorting::in_place_sort::sort(&mut data);
    // println!("{:?}", data);
    // sorting::out_of_place_sort::sort(&mut data);
    // println!("{:?}", data);
    println!("{:?}", data);
}
