//! Random synthetic observations, for testing software that uses NEWS2.
//!
//! # What is generated
//!
//! Each measurement is drawn on its own:
//!
//! - Respiration rate, oxygen saturation, systolic blood pressure, pulse rate,
//!   and temperature follow a [`Spread`]: half the time from the normal range
//!   (the band that scores 0), otherwise from a wide range that reaches every
//!   scoring band.
//! - The oxygen saturation scale is Scale 2 one time in four, because Scale 2
//!   is for a minority of patients.
//! - Air or oxygen is oxygen one time in two.
//! - Consciousness is alert half the time, and otherwise confusion, voice,
//!   pain, or unresponsive, equally. Otherwise almost every set would have a
//!   red score.
//!
//! So the output reaches every trigger level, and every score of every
//! parameter. The unit tests below check both.
//!
//! # What is not
//!
//! The measurements are independent, so a set is not physiologically
//! consistent: a high pulse does not come with a low blood pressure, as it
//! might in shock. The output is synthetic, not patient data, and is not
//! clinical evidence.
//!
//! # Repeatability
//!
//! The generator is [`SplitMix64`], written out here rather than taken from a
//! crate, because general-purpose crates such as `rand` do not promise that
//! a seed gives the same numbers in their next release. Here, a seed gives the
//! same observations in every release of this program, unless the
//! distribution above is changed on purpose.
//!
//! # Example
//!
//! This is a binary, so this example is not run as a doc test. The unit tests
//! below do the same.
//!
//! ```ignore
//! let mut rng = SplitMix64::new(42);
//! for _ in 0..10 {
//!     let observations = observations(&mut rng);
//!     println!("{}", observations.score().aggregate());
//! }
//! ```

use std::ops::RangeInclusive;
use std::time::{SystemTime, UNIX_EPOCH};

use united_kingdom_national_early_warning_score as news2;

/// The SplitMix64 random number generator, by Sebastiano Vigna.
///
/// Small, fast, and good enough for test data. Not for cryptography.
/// Reference: <https://prng.di.unimi.it/splitmix64.c>.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// Creates a generator. Every seed, including 0, is fine.
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        // The constants are from the reference implementation.
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A random number within `range`, inclusive of both ends.
    ///
    /// It multiplies the 64 random bits by the size of the range and keeps the
    /// top 64 bits of the product (Lemire's method). The bias is below 2⁻⁵⁰
    /// for these small ranges, which does not matter for test data.
    ///
    /// # Panics
    ///
    /// Panics if the range is empty.
    pub fn range(&mut self, range: RangeInclusive<u64>) -> u64 {
        let (low, high) = range.into_inner();
        assert!(low <= high, "empty range {low}..={high}");
        // In u128, so that the full range 0..=u64::MAX does not overflow.
        let size = u128::from(high - low) + 1;
        let offset = (u128::from(self.next_u64()) * size) >> 64;
        // offset < size <= 2⁶⁴, so it fits.
        low + offset as u64
    }

    /// True one time in `n`, on average.
    pub fn one_in(&mut self, n: u64) -> bool {
        self.range(0..=n - 1) == 0
    }

    /// A random number following `spread`: half the time from its normal
    /// range, otherwise from its wide range.
    pub fn spread(&mut self, spread: &Spread) -> u64 {
        let range = if self.one_in(2) {
            &spread.normal
        } else {
            &spread.wide
        };
        self.range(range.clone())
    }
}

/// Where a random measurement falls.
#[derive(Clone, Debug)]
pub struct Spread {
    /// The band that scores 0.
    pub normal: RangeInclusive<u64>,
    /// A range past both ends of the outermost scoring bands, so it reaches
    /// every band. Kept within values a monitor might show.
    pub wide: RangeInclusive<u64>,
}

/// Breaths per minute. Normal 12–20; the outer bands are ≤8 and ≥25.
pub const RESPIRATION_RATE: Spread = Spread {
    normal: 12..=20,
    wide: 4..=40,
};

/// SpO₂, in percent. Normal is the Scale 1 band ≥96. The outer bands are
/// ≤91 on Scale 1, and ≤83 or ≥97 on oxygen on Scale 2.
///
/// On Scale 2 with oxygen, the "normal" 96–100 scores 2 or 3. That is
/// intended: it tests over-oxygenation, which only Scale 2 scores.
pub const OXYGEN_SATURATION: Spread = Spread {
    normal: 96..=100,
    wide: 75..=100,
};

/// Systolic blood pressure, in mmHg. Normal 111–219; the outer bands are ≤90
/// and ≥220.
pub const SYSTOLIC_BLOOD_PRESSURE: Spread = Spread {
    normal: 111..=219,
    wide: 70..=240,
};

/// Beats per minute. Normal 51–90; the outer bands are ≤40 and ≥131.
pub const PULSE_RATE: Spread = Spread {
    normal: 51..=90,
    wide: 30..=160,
};

/// Tenths of a degree Celsius, so that every value is exact to 0.1 °C.
/// Normal 36.1–38.0 °C; the outer bands are ≤35.0 and ≥39.1 °C.
pub const TEMPERATURE_TENTHS: Spread = Spread {
    normal: 361..=380,
    wide: 340..=410,
};

/// One random, complete set of synthetic observations.
///
/// The order of the draws is part of what a seed means: changing it changes
/// the output for every seed.
pub fn observations(rng: &mut SplitMix64) -> news2::Observations {
    // Each spread fits its type, and is valid for the library, so the
    // conversions and `expect`s below cannot fail. The unit tests check it.
    let respiration_rate = rng.spread(&RESPIRATION_RATE) as u16;
    let oxygen_saturation = news2::OxygenSaturation::new(rng.spread(&OXYGEN_SATURATION) as u8)
        .expect("oxygen saturation spread is within 0 to 100");
    let oxygen_saturation_scale = if rng.one_in(4) {
        news2::OxygenSaturationScale::Scale2
    } else {
        news2::OxygenSaturationScale::Scale1
    };
    let air_or_oxygen = if rng.one_in(2) {
        news2::AirOrOxygen::Air
    } else {
        news2::AirOrOxygen::Oxygen
    };
    let systolic_blood_pressure = rng.spread(&SYSTOLIC_BLOOD_PRESSURE) as u16;
    let pulse_rate = rng.spread(&PULSE_RATE) as u16;
    let consciousness = match rng.range(0..=7) {
        0..=3 => news2::Consciousness::Alert,
        4 => news2::Consciousness::Confusion,
        5 => news2::Consciousness::Voice,
        6 => news2::Consciousness::Pain,
        _ => news2::Consciousness::Unresponsive,
    };
    let temperature =
        news2::Temperature::from_celsius(rng.spread(&TEMPERATURE_TENTHS) as f64 / 10.0)
            .expect("temperature spread is within 10.0 to 50.0 °C");
    news2::Observations {
        respiration_rate,
        oxygen_saturation,
        oxygen_saturation_scale,
        air_or_oxygen,
        systolic_blood_pressure,
        pulse_rate,
        consciousness,
        temperature,
    }
}

/// A seed from the clock, for when none is given. Different on each run,
/// unless two runs start in the same nanosecond.
pub fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        // Keeps the low 64 bits of the nanoseconds: the ones that change.
        .map_or(0, |elapsed| elapsed.as_nanos() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Output of the reference implementation, so that the generator, and so
    /// every seed's output, never changes by accident.
    #[test]
    fn matches_reference_splitmix64() {
        let mut rng = SplitMix64::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);

        let mut rng = SplitMix64::new(1_234_567);
        assert_eq!(rng.next_u64(), 0x599E_D017_FB08_FC85);
        assert_eq!(rng.next_u64(), 0x2C73_F084_5854_0FA5);
        assert_eq!(rng.next_u64(), 0x883E_BCE5_A3F2_7C77);
    }

    #[test]
    fn range_is_inclusive_and_reaches_both_ends() {
        let mut rng = SplitMix64::new(1);
        let mut seen = [false; 6];
        for _ in 0..10_000 {
            let n = rng.range(1..=6);
            assert!((1..=6).contains(&n));
            seen[n as usize - 1] = true;
        }
        assert!(seen.iter().all(|&s| s), "{seen:?}");
    }

    #[test]
    fn range_edge_cases() {
        let mut rng = SplitMix64::new(1);
        assert_eq!(rng.range(5..=5), 5);
        // The full range must not overflow.
        rng.range(0..=u64::MAX);
        rng.range(u64::MAX..=u64::MAX);
    }

    #[test]
    #[should_panic(expected = "empty range")]
    fn range_refuses_an_empty_range() {
        #[allow(clippy::reversed_empty_ranges)]
        SplitMix64::new(1).range(2..=1);
    }

    #[test]
    fn same_seed_same_observations() {
        let (mut a, mut b) = (SplitMix64::new(42), SplitMix64::new(42));
        for _ in 0..100 {
            assert_eq!(observations(&mut a), observations(&mut b));
        }
        let mut c = SplitMix64::new(43);
        let mut a = SplitMix64::new(42);
        assert!((0..10).any(|_| observations(&mut a) != observations(&mut c)));
    }

    /// The first rows of `news2 generate --seed 1`, as shown in the docs.
    #[test]
    fn seed_1_matches_the_documentation() {
        let mut rng = SplitMix64::new(1);
        let first = observations(&mut rng);
        assert_eq!(first.respiration_rate, 31);
        assert_eq!(first.oxygen_saturation.percent(), 86);
        assert_eq!(first.systolic_blood_pressure, 159);
        assert_eq!(first.pulse_rate, 82);
        assert_eq!(first.temperature.celsius(), 37.2);
        assert_eq!(first.score().aggregate(), 8);
    }

    /// A set with every parameter normal, to vary one at a time.
    fn normal() -> news2::Observations {
        news2::Observations {
            respiration_rate: 16,
            oxygen_saturation: news2::OxygenSaturation::new(98).unwrap(),
            oxygen_saturation_scale: news2::OxygenSaturationScale::Scale1,
            air_or_oxygen: news2::AirOrOxygen::Air,
            systolic_blood_pressure: 120,
            pulse_rate: 70,
            consciousness: news2::Consciousness::Alert,
            temperature: news2::Temperature::from_celsius(37.0).unwrap(),
        }
    }

    /// A parameter's name, its spread, and how to score one value of it.
    type Case = (&'static str, Spread, fn(u64) -> u8);

    /// Every spread.
    fn spreads() -> [Case; 5] {
        [
            ("respiration rate", RESPIRATION_RATE, |n| {
                news2::Observations {
                    respiration_rate: n as u16,
                    ..normal()
                }
                .score()
                .respiration_rate
            }),
            ("oxygen saturation", OXYGEN_SATURATION, |n| {
                news2::Observations {
                    oxygen_saturation: news2::OxygenSaturation::new(n as u8).unwrap(),
                    ..normal()
                }
                .score()
                .oxygen_saturation
            }),
            ("systolic blood pressure", SYSTOLIC_BLOOD_PRESSURE, |n| {
                news2::Observations {
                    systolic_blood_pressure: n as u16,
                    ..normal()
                }
                .score()
                .systolic_blood_pressure
            }),
            ("pulse rate", PULSE_RATE, |n| {
                news2::Observations {
                    pulse_rate: n as u16,
                    ..normal()
                }
                .score()
                .pulse_rate
            }),
            ("temperature", TEMPERATURE_TENTHS, |n| {
                news2::Observations {
                    temperature: news2::Temperature::from_celsius(n as f64 / 10.0).unwrap(),
                    ..normal()
                }
                .score()
                .temperature
            }),
        ]
    }

    #[test]
    fn normal_ranges_score_0() {
        for (name, spread, score) in spreads() {
            for n in spread.normal {
                assert_eq!(score(n), 0, "{name} {n}");
            }
        }
    }

    #[test]
    fn wide_ranges_reach_every_score() {
        for (name, spread, score) in spreads() {
            assert!(spread.wide.contains(spread.normal.start()), "{name}");
            assert!(spread.wide.contains(spread.normal.end()), "{name}");
            let mut seen = [false; 4];
            for n in spread.wide {
                seen[usize::from(score(n))] = true;
            }
            assert_eq!(seen, [true; 4], "{name}");
        }
    }

    #[test]
    fn observations_follow_the_distribution() {
        let mut rng = SplitMix64::new(7);
        let count = 20_000;
        let (mut scale2, mut oxygen, mut alert) = (0, 0, 0);
        let mut triggers = Vec::new();
        for _ in 0..count {
            let o = observations(&mut rng);
            assert!(
                RESPIRATION_RATE
                    .wide
                    .contains(&u64::from(o.respiration_rate))
            );
            assert!(
                OXYGEN_SATURATION
                    .wide
                    .contains(&u64::from(o.oxygen_saturation.percent()))
            );
            assert!(
                SYSTOLIC_BLOOD_PRESSURE
                    .wide
                    .contains(&u64::from(o.systolic_blood_pressure))
            );
            assert!(PULSE_RATE.wide.contains(&u64::from(o.pulse_rate)));
            let tenths = (o.temperature.celsius() * 10.0).round() as u64;
            assert!(TEMPERATURE_TENTHS.wide.contains(&tenths));
            scale2 +=
                usize::from(o.oxygen_saturation_scale == news2::OxygenSaturationScale::Scale2);
            oxygen += usize::from(o.air_or_oxygen == news2::AirOrOxygen::Oxygen);
            alert += usize::from(o.consciousness == news2::Consciousness::Alert);
            let trigger = o.score().trigger();
            if !triggers.contains(&trigger) {
                triggers.push(trigger);
            }
        }
        // Proportions within a few percent of the intended ones.
        let share = |n: usize| n as f64 / f64::from(count);
        assert!((share(scale2) - 0.25).abs() < 0.02, "{}", share(scale2));
        assert!((share(oxygen) - 0.5).abs() < 0.02, "{}", share(oxygen));
        assert!((share(alert) - 0.5).abs() < 0.02, "{}", share(alert));
        assert_eq!(triggers.len(), 5, "{triggers:?}");
    }
}
