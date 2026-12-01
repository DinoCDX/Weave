use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockError {
    StepNotPositive,
    MaxStepsZero,
    ClampNotPositive,
}

impl fmt::Display for ClockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StepNotPositive => write!(
                f,
                "the fixed step must be a positive, finite number of seconds"
            ),
            Self::MaxStepsZero => write!(f, "at least one step per frame must be allowed"),
            Self::ClampNotPositive => write!(
                f,
                "the frame clamp must be a positive, finite number of seconds"
            ),
        }
    }
}

impl std::error::Error for ClockError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedClock {
    step: f64,
    max_steps: u32,
    frame_clamp: f64,
    accumulator: f64,
}

impl FixedClock {
    pub const DEFAULT_FRAME_CLAMP: f64 = 0.25;
    const STEP_TOLERANCE: f64 = 1e-9;

    pub fn new(step: f64, max_steps: u32) -> Result<Self, ClockError> {
        if !step.is_finite() || step <= 0.0 {
            return Err(ClockError::StepNotPositive);
        }
        if max_steps == 0 {
            return Err(ClockError::MaxStepsZero);
        }
        Ok(Self {
            step,
            max_steps,
            frame_clamp: Self::DEFAULT_FRAME_CLAMP,
            accumulator: 0.0,
        })
    }

    pub fn with_frame_clamp(mut self, clamp: f64) -> Result<Self, ClockError> {
        if !clamp.is_finite() || clamp <= 0.0 {
            return Err(ClockError::ClampNotPositive);
        }
        self.frame_clamp = clamp;
        Ok(self)
    }

    pub fn step(&self) -> f64 {
        self.step
    }

    pub fn alpha(&self) -> f64 {
        (self.accumulator / self.step).clamp(0.0, 1.0)
    }

    pub fn advance(&mut self, frame_seconds: f64) -> u32 {
        let frame = if frame_seconds.is_finite() {
            frame_seconds.clamp(0.0, self.frame_clamp)
        } else {
            0.0
        };
        self.accumulator += frame;
        let due = (self.accumulator / self.step + Self::STEP_TOLERANCE).floor();
        if due > f64::from(self.max_steps) {
            self.accumulator = 0.0;
            return self.max_steps;
        }
        let steps = due as u32;
        self.accumulator = (self.accumulator - f64::from(steps) * self.step).max(0.0);
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sixty_hertz_step_runs_once_per_sixtieth_of_a_second() {
        let mut clock = FixedClock::new(1.0 / 60.0, 8).expect("valid");
        for _ in 0..60 {
            assert_eq!(clock.advance(1.0 / 60.0), 1);
        }
    }

    #[test]
    fn leftover_time_carries_into_the_next_frame_and_sets_alpha() {
        let mut clock = FixedClock::new(0.1, 8).expect("valid");
        assert_eq!(clock.advance(0.25), 2);
        assert!((clock.alpha() - 0.5).abs() < 1e-9);
        assert_eq!(
            clock.advance(0.05),
            1,
            "a step that is due at exact boundaries is not lost to rounding"
        );
        assert!(clock.alpha() < 1e-9);
    }

    #[test]
    fn a_long_frame_is_clamped_so_the_simulation_slows_down_instead_of_spiralling() {
        let mut clock = FixedClock::new(1.0 / 60.0, 8).expect("valid");
        assert_eq!(clock.advance(10.0), 8);
        let mut tight = FixedClock::new(0.01, 4)
            .expect("valid")
            .with_frame_clamp(0.2)
            .expect("valid");
        assert_eq!(tight.advance(5.0), 4);
        assert_eq!(tight.alpha(), 0.0, "time beyond the step cap is discarded");
    }

    #[test]
    fn non_finite_and_negative_frames_count_as_no_time() {
        let mut clock = FixedClock::new(0.1, 8).expect("valid");
        assert_eq!(clock.advance(f64::NAN), 0);
        assert_eq!(clock.advance(f64::INFINITY), 0);
        assert_eq!(clock.advance(-3.0), 0);
    }

    #[test]
    fn the_same_frame_sequence_gives_the_same_step_sequence() {
        let frames = [0.016, 0.033, 0.0, 0.25, 0.007, 0.1, 0.12];
        let run = || {
            let mut clock = FixedClock::new(1.0 / 60.0, 8).expect("valid");
            frames
                .iter()
                .map(|f| clock.advance(*f))
                .collect::<Vec<u32>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn invalid_configurations_are_refused() {
        assert_eq!(FixedClock::new(0.0, 4), Err(ClockError::StepNotPositive));
        assert_eq!(
            FixedClock::new(f64::NAN, 4),
            Err(ClockError::StepNotPositive)
        );
        assert_eq!(FixedClock::new(0.1, 0), Err(ClockError::MaxStepsZero));
        assert_eq!(
            FixedClock::new(0.1, 4)
                .expect("valid")
                .with_frame_clamp(-1.0),
            Err(ClockError::ClampNotPositive)
        );
    }
}
