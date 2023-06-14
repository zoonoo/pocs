pub trait Sortable {
    fn lenn(&self) -> u64;
    fn less(&self, i: u64, j: u64) -> bool;
    fn swap(&mut self, i: u64, j: u64);
}

impl<const N: usize> Sortable for &mut [u64; N] {
    fn lenn(&self) -> u64 {
        self.len() as u64
    }

    fn less(&self, i: u64, j: u64) -> bool {
        self[i as usize] < self[j as usize]
    }

    fn swap(&mut self, i: u64, j: u64) {
        let tmp = self[i as usize];
        self[i as usize] = self[j as usize];
        self[j as usize] = tmp;
    }
}
