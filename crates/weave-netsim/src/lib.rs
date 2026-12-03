use std::fmt;

use weave_heart::WorldRandom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkModel {
    pub latency_ticks: u32,
    pub jitter_ticks: u32,
    pub loss_permille: u16,
    pub duplicate_permille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetSimError {
    LossOutOfRange(u16),
    DuplicateOutOfRange(u16),
}

impl fmt::Display for NetSimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LossOutOfRange(value) => {
                write!(f, "loss is in per mille, 0 to 1000; got {value}")
            }
            Self::DuplicateOutOfRange(value) => {
                write!(f, "duplication is in per mille, 0 to 1000; got {value}")
            }
        }
    }
}

impl std::error::Error for NetSimError {}

impl LinkModel {
    pub const PERFECT: Self = Self {
        latency_ticks: 0,
        jitter_ticks: 0,
        loss_permille: 0,
        duplicate_permille: 0,
    };

    pub fn validate(&self) -> Result<(), NetSimError> {
        if self.loss_permille > 1000 {
            return Err(NetSimError::LossOutOfRange(self.loss_permille));
        }
        if self.duplicate_permille > 1000 {
            return Err(NetSimError::DuplicateOutOfRange(self.duplicate_permille));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InFlight<T> {
    deliver_at: u64,
    sequence: u64,
    payload: T,
}

#[derive(Debug, Clone)]
pub struct SimLink<T> {
    model: LinkModel,
    random: WorldRandom,
    now: u64,
    sequence: u64,
    in_flight: Vec<InFlight<T>>,
    dropped: u64,
    duplicated: u64,
}

impl<T: Clone> SimLink<T> {
    pub fn new(model: LinkModel, seed: u64) -> Result<Self, NetSimError> {
        model.validate()?;
        Ok(Self {
            model,
            random: WorldRandom::new(seed),
            now: 0,
            sequence: 0,
            in_flight: Vec::new(),
            dropped: 0,
            duplicated: 0,
        })
    }

    pub fn send(&mut self, payload: T) {
        if self.roll(self.model.loss_permille) {
            self.dropped += 1;
            return;
        }
        let copies = if self.roll(self.model.duplicate_permille) {
            self.duplicated += 1;
            2
        } else {
            1
        };
        for _ in 0..copies {
            let jitter = if self.model.jitter_ticks == 0 {
                0
            } else {
                u64::from(self.random.below(self.model.jitter_ticks + 1))
            };
            let deliver_at = self.now + u64::from(self.model.latency_ticks) + jitter;
            self.in_flight.push(InFlight {
                deliver_at,
                sequence: self.sequence,
                payload: payload.clone(),
            });
            self.sequence += 1;
        }
    }

    pub fn advance(&mut self) -> Vec<T> {
        self.now += 1;
        let mut due: Vec<InFlight<T>> = Vec::new();
        let mut pending = Vec::with_capacity(self.in_flight.len());
        for message in self.in_flight.drain(..) {
            if message.deliver_at <= self.now {
                due.push(message);
            } else {
                pending.push(message);
            }
        }
        self.in_flight = pending;
        due.sort_by_key(|m| (m.deliver_at, m.sequence));
        due.into_iter().map(|m| m.payload).collect()
    }

    pub fn in_flight(&self) -> usize {
        self.in_flight.len()
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn duplicated(&self) -> u64 {
        self.duplicated
    }

    fn roll(&mut self, permille: u16) -> bool {
        permille > 0 && self.random.below(1000) < u32::from(permille)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(model: LinkModel, seed: u64, sends: u32) -> Vec<(u64, u32)> {
        let mut link: SimLink<u32> = SimLink::new(model, seed).expect("valid model");
        let mut trace = Vec::new();
        for i in 0..sends {
            link.send(i);
            for delivered in link.advance() {
                trace.push((link.now, delivered));
            }
        }
        for _ in 0..100 {
            for delivered in link.advance() {
                trace.push((link.now, delivered));
            }
        }
        trace
    }

    #[test]
    fn a_perfect_link_delivers_everything_once_in_order_on_the_next_tick() {
        let delivered = run(LinkModel::PERFECT, 1, 50);
        let values: Vec<u32> = delivered.iter().map(|(_, v)| *v).collect();
        assert_eq!(values, (0..50).collect::<Vec<u32>>());
        assert!(
            delivered
                .iter()
                .all(|(tick, value)| *tick == u64::from(*value) + 1)
        );
    }

    #[test]
    fn latency_delays_every_message_by_exactly_that_many_ticks_without_jitter() {
        let model = LinkModel {
            latency_ticks: 7,
            jitter_ticks: 0,
            loss_permille: 0,
            duplicate_permille: 0,
        };
        let delivered = run(model, 2, 20);
        assert!(
            delivered
                .iter()
                .all(|(tick, value)| *tick == u64::from(*value) + 7)
        );
    }

    #[test]
    fn the_same_seed_gives_the_same_delivery_trace() {
        let model = LinkModel {
            latency_ticks: 2,
            jitter_ticks: 5,
            loss_permille: 150,
            duplicate_permille: 50,
        };
        assert_eq!(run(model, 42, 500), run(model, 42, 500));
        assert_ne!(run(model, 42, 500), run(model, 43, 500));
    }

    #[test]
    fn loss_matches_the_requested_rate_within_a_small_tolerance() {
        let model = LinkModel {
            latency_ticks: 0,
            jitter_ticks: 0,
            loss_permille: 200,
            duplicate_permille: 0,
        };
        let mut link: SimLink<u32> = SimLink::new(model, 7).expect("valid");
        let sends = 20_000u32;
        for i in 0..sends {
            link.send(i);
        }
        let observed = link.dropped() as f64 / f64::from(sends);
        assert!((observed - 0.2).abs() < 0.01, "observed loss {observed}");
    }

    #[test]
    fn jitter_reorders_messages_and_nothing_else_changes_the_set() {
        let model = LinkModel {
            latency_ticks: 1,
            jitter_ticks: 6,
            loss_permille: 0,
            duplicate_permille: 0,
        };
        let delivered = run(model, 9, 200);
        let values: Vec<u32> = delivered.iter().map(|(_, v)| *v).collect();
        assert!(
            values.windows(2).any(|pair| pair[0] > pair[1]),
            "jitter should reorder some messages"
        );
        let mut sorted = values.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..200).collect::<Vec<u32>>());
    }

    #[test]
    fn duplication_delivers_extra_copies_at_the_requested_rate() {
        let model = LinkModel {
            latency_ticks: 0,
            jitter_ticks: 0,
            loss_permille: 0,
            duplicate_permille: 300,
        };
        let mut link: SimLink<u32> = SimLink::new(model, 11).expect("valid");
        let sends = 10_000u32;
        let mut delivered = 0u64;
        for i in 0..sends {
            link.send(i);
            delivered += link.advance().len() as u64;
        }
        assert_eq!(delivered, u64::from(sends) + link.duplicated());
        let rate = link.duplicated() as f64 / f64::from(sends);
        assert!((rate - 0.3).abs() < 0.015, "observed duplication {rate}");
    }

    #[test]
    fn messages_still_in_flight_are_reported_until_they_arrive() {
        let model = LinkModel {
            latency_ticks: 3,
            jitter_ticks: 0,
            loss_permille: 0,
            duplicate_permille: 0,
        };
        let mut link: SimLink<u32> = SimLink::new(model, 1).expect("valid");
        link.send(1);
        assert_eq!(link.in_flight(), 1);
        link.advance();
        link.advance();
        assert_eq!(link.in_flight(), 1);
        assert_eq!(link.advance(), vec![1]);
        assert_eq!(link.in_flight(), 0);
    }

    #[test]
    fn rates_above_one_thousand_per_mille_are_refused() {
        let bad_loss = LinkModel {
            loss_permille: 1001,
            ..LinkModel::PERFECT
        };
        let bad_dup = LinkModel {
            duplicate_permille: 2000,
            ..LinkModel::PERFECT
        };
        assert_eq!(
            SimLink::<u32>::new(bad_loss, 0).err(),
            Some(NetSimError::LossOutOfRange(1001))
        );
        assert_eq!(
            SimLink::<u32>::new(bad_dup, 0).err(),
            Some(NetSimError::DuplicateOutOfRange(2000))
        );
    }
}
