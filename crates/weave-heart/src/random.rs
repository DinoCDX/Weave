#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldRandom {
    state: u64,
}

impl WorldRandom {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn reseed(&mut self, seed: u64) {
        self.state = seed;
    }

    pub const fn state(&self) -> u64 {
        self.state
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        ((u128::from(self.next_u64()) * u128::from(bound)) >> 64) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_output_for_seed_zero_matches_the_published_splitmix64_value() {
        assert_eq!(WorldRandom::new(0).next_u64(), 0xE220_A839_7B1D_CDAF);
    }

    #[test]
    fn the_same_seed_gives_the_same_sequence_and_another_seed_does_not() {
        let mut a = WorldRandom::new(42);
        let mut b = WorldRandom::new(42);
        let mut c = WorldRandom::new(43);
        let first: Vec<u64> = (0..16).map(|_| a.next_u64()).collect();
        let again: Vec<u64> = (0..16).map(|_| b.next_u64()).collect();
        let other: Vec<u64> = (0..16).map(|_| c.next_u64()).collect();
        assert_eq!(first, again);
        assert_ne!(first, other);
    }

    #[test]
    fn unit_values_are_in_the_half_open_interval() {
        let mut r = WorldRandom::new(7);
        for _ in 0..10_000 {
            let v = r.unit();
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    fn below_stays_under_its_bound_and_zero_bound_gives_zero() {
        let mut r = WorldRandom::new(9);
        for _ in 0..10_000 {
            assert!(r.below(6) < 6);
        }
        assert_eq!(r.below(0), 0);
    }

    #[test]
    fn reseeding_restarts_the_sequence() {
        let mut r = WorldRandom::new(5);
        let first = r.next_u64();
        r.next_u64();
        r.reseed(5);
        assert_eq!(r.next_u64(), first);
    }
}
