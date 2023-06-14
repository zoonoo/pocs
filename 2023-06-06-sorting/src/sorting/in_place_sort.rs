use crate::sorting::sortable::Sortable;

pub fn sort<T: Sortable>(mut data: T) {
    let n = data.lenn();
    for i in 0..n {
        for j in i + 1..n {
            if data.less(j, i) {
                data.swap(i, j);
            }
        }
    }
}
