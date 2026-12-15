use super::Rank;
pub struct Rated {
    pub index: usize,
    pub rank: Rank,
    pub recent: usize,
    pub measured: Option<(u64, bool)>,
}

pub struct Selection {
    pub first: usize,
    pub following: Vec<usize>,
    pub estimates: Vec<(usize, u64)>,
}
impl Selection {
    pub fn estimated(&self, index: usize) -> Option<u64> {
        self.estimates
            .iter()
            .find_map(|(i, bytes)| (*i == index).then_some(*bytes))
    }
}
