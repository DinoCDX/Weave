use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use crate::{BenchError, Stats, summarise};

#[derive(Debug, Default)]
pub struct Zones {
    samples: BTreeMap<&'static str, Vec<Duration>>,
}

impl Zones {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, zone: &'static str, elapsed: Duration) {
        self.samples.entry(zone).or_default().push(elapsed);
    }

    pub fn time<T>(&mut self, zone: &'static str, work: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let value = work();
        self.record(zone, start.elapsed());
        value
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.samples.keys().copied().collect()
    }

    pub fn stats(&self, zone: &'static str) -> Result<Stats, BenchError> {
        let mut samples = self.samples.get(zone).cloned().unwrap_or_default();
        summarise(&mut samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_collect_samples_under_their_names_and_summarise_them() {
        let mut zones = Zones::new();
        zones.record("tick", Duration::from_micros(10));
        zones.record("tick", Duration::from_micros(30));
        zones.record("save", Duration::from_micros(5));
        assert_eq!(zones.names(), vec!["save", "tick"]);
        let tick = zones.stats("tick").expect("has samples");
        assert_eq!(
            (tick.runs, tick.min, tick.max),
            (2, Duration::from_micros(10), Duration::from_micros(30))
        );
    }

    #[test]
    fn timing_a_closure_returns_its_value_and_records_one_sample() {
        let mut zones = Zones::new();
        let answer = zones.time("work", || 6 * 7);
        assert_eq!(answer, 42);
        assert_eq!(zones.stats("work").expect("one sample").runs, 1);
    }

    #[test]
    fn a_zone_that_never_ran_is_an_error_not_a_zero() {
        assert_eq!(Zones::new().stats("missing"), Err(BenchError::NoSamples));
    }
}
