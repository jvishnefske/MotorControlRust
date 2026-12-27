//! LED blink sequencing (FR-010, FR-011, FR-012, FR-031).
//!
//! The firmware alternates two LEDs: in the [`Phase::High`] phase LED1 (PE0)
//! is driven high and LED2 (PE1) low, in [`Phase::Low`] the other way round.
//! Each phase lasts [`PHASE_MS`] milliseconds.

/// Length of one blink phase in milliseconds (FR-012).
pub const PHASE_MS: u64 = 300;

/// Output levels of the two status LEDs for one phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Levels {
    /// `true` drives LED1 (PE0) high.
    pub led1_high: bool,
    /// `true` drives LED2 (PE1) high.
    pub led2_high: bool,
}

/// One half of the blink cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// LED1 high, LED2 low.
    High,
    /// LED1 low, LED2 high.
    Low,
}

impl Phase {
    /// The phase the firmware starts in after reset.
    pub const FIRST: Phase = Phase::High;

    /// LED levels to drive during this phase.
    #[must_use]
    pub const fn levels(self) -> Levels {
        match self {
            Phase::High => Levels {
                led1_high: true,
                led2_high: false,
            },
            Phase::Low => Levels {
                led1_high: false,
                led2_high: true,
            },
        }
    }

    /// The phase that follows this one.
    #[must_use]
    pub const fn next(self) -> Phase {
        match self {
            Phase::High => Phase::Low,
            Phase::Low => Phase::High,
        }
    }

    /// Name logged over RTT when the phase starts (FR-031).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Phase::High => "high",
            Phase::Low => "low",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Levels, Phase, PHASE_MS};

    #[test]
    fn starts_with_led1_on() {
        assert_eq!(Phase::FIRST, Phase::High);
        assert_eq!(
            Phase::FIRST.levels(),
            Levels {
                led1_high: true,
                led2_high: false
            }
        );
    }

    #[test]
    fn low_phase_swaps_the_leds() {
        assert_eq!(
            Phase::Low.levels(),
            Levels {
                led1_high: false,
                led2_high: true
            }
        );
    }

    #[test]
    fn leds_are_never_on_together() {
        for phase in [Phase::High, Phase::Low] {
            let levels = phase.levels();
            assert_ne!(levels.led1_high, levels.led2_high, "{phase:?}");
        }
    }

    #[test]
    fn phases_alternate() {
        assert_eq!(Phase::High.next(), Phase::Low);
        assert_eq!(Phase::Low.next(), Phase::High);
        let mut phase = Phase::FIRST;
        for _ in 0..4 {
            phase = phase.next();
        }
        assert_eq!(phase, Phase::FIRST, "two full cycles end where they began");
    }

    #[test]
    fn labels_match_the_rtt_log() {
        assert_eq!(Phase::High.label(), "high");
        assert_eq!(Phase::Low.label(), "low");
    }

    #[test]
    fn phase_length_is_the_fr_012_interval() {
        assert_eq!(PHASE_MS, 300);
    }
}
