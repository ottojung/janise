use super::Bins;

impl Bins {
    pub fn staged_bytes(&self, pool: u64) -> u64 {
        self.credit(pool, false)
    }
    pub fn blocked_bytes(&self, pool: u64) -> u64 {
        self.credit(pool, true)
    }
    fn credit(&self, pool: u64, blocked: bool) -> u64 {
        self.staged
            .iter()
            .filter(|e| e.pool == pool && e.blocked == blocked)
            .map(|e| e.bytes)
            .fold(0, u64::saturating_add)
    }
}
