//! SplitMix64: small, seedable and reproducible. Not for cryptography.

#[derive(Clone, Debug)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Counts of `shots` draws from a discrete distribution.
    pub fn sample(&mut self, probabilities: &[f64], shots: u64) -> Vec<u64> {
        let cumulative: Vec<f64> = probabilities
            .iter()
            .scan(0.0, |total, p| {
                *total += p;
                Some(*total)
            })
            .collect();
        let total = cumulative.last().copied().unwrap_or_default();
        let mut counts = vec![0; probabilities.len()];
        for _ in 0..shots {
            let x = self.next_f64() * total;
            let i = cumulative.partition_point(|&c| c <= x);
            counts[i.min(probabilities.len() - 1)] += 1;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_reference_sequence() {
        let mut r = SplitMix64::new(0);
        assert_eq!(r.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(r.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    }

    #[test]
    fn never_samples_impossible_outcomes() {
        let counts = SplitMix64::new(7).sample(&[0.5, 0.0, 0.5, 0.0], 10_000);
        assert_eq!((counts[1], counts[3]), (0, 0));
        assert_eq!(counts.iter().sum::<u64>(), 10_000);
        assert!(counts[0].abs_diff(5_000) < 250);
    }
}
