use core::fmt;

use crate::{AirOrOxygen, Consciousness, Observations, OxygenSaturationScale};

/// The NEWS2 score of each parameter. Create it with [`Observations::score`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Score {
    /// Respiration rate: 0 to 3.
    pub respiration_rate: u8,
    /// Oxygen saturation: 0 to 3.
    pub oxygen_saturation: u8,
    /// Air or oxygen: 0 or 2.
    pub air_or_oxygen: u8,
    /// Systolic blood pressure: 0 to 3.
    pub systolic_blood_pressure: u8,
    /// Pulse rate: 0 to 3.
    pub pulse_rate: u8,
    /// Consciousness: 0 or 3.
    pub consciousness: u8,
    /// Temperature: 0 to 3.
    pub temperature: u8,
}

impl Score {
    pub(crate) const fn new(o: &Observations) -> Self {
        Self {
            respiration_rate: match o.respiration_rate {
                0..=8 => 3,
                9..=11 => 1,
                12..=20 => 0,
                21..=24 => 2,
                25.. => 3,
            },
            oxygen_saturation: oxygen_saturation(
                o.oxygen_saturation.percent(),
                o.oxygen_saturation_scale,
                o.air_or_oxygen,
            ),
            air_or_oxygen: match o.air_or_oxygen {
                AirOrOxygen::Air => 0,
                AirOrOxygen::Oxygen => 2,
            },
            systolic_blood_pressure: match o.systolic_blood_pressure {
                0..=90 => 3,
                91..=100 => 2,
                101..=110 => 1,
                111..=219 => 0,
                220.. => 3,
            },
            pulse_rate: match o.pulse_rate {
                0..=40 => 3,
                41..=50 => 1,
                51..=90 => 0,
                91..=110 => 1,
                111..=130 => 2,
                131.. => 3,
            },
            consciousness: match o.consciousness {
                Consciousness::Alert => 0,
                Consciousness::Confusion
                | Consciousness::Voice
                | Consciousness::Pain
                | Consciousness::Unresponsive => 3,
            },
            temperature: match o.temperature.tenths() {
                0..=350 => 3,
                351..=360 => 1,
                361..=380 => 0,
                381..=390 => 1,
                391.. => 2,
            },
        }
    }

    /// The aggregate score: 0 to 20.
    pub const fn aggregate(&self) -> u8 {
        self.respiration_rate
            + self.oxygen_saturation
            + self.air_or_oxygen
            + self.systolic_blood_pressure
            + self.pulse_rate
            + self.consciousness
            + self.temperature
    }

    /// Whether any single parameter scores 3, whatever the aggregate.
    pub const fn has_red_score(&self) -> bool {
        self.respiration_rate == 3
            || self.oxygen_saturation == 3
            || self.systolic_blood_pressure == 3
            || self.pulse_rate == 3
            || self.consciousness == 3
            || self.temperature == 3
    }

    /// The most urgent trigger level reached.
    pub const fn trigger(&self) -> Trigger {
        match self.aggregate() {
            7.. => Trigger::High,
            5..=6 => Trigger::Medium,
            _ if self.has_red_score() => Trigger::SingleRed,
            1..=4 => Trigger::Low,
            0 => Trigger::None,
        }
    }
}

const fn oxygen_saturation(percent: u8, scale: OxygenSaturationScale, gas: AirOrOxygen) -> u8 {
    match scale {
        OxygenSaturationScale::Scale1 => match percent {
            0..=91 => 3,
            92..=93 => 2,
            94..=95 => 1,
            96.. => 0,
        },
        OxygenSaturationScale::Scale2 => match (percent, gas) {
            (0..=83, _) => 3,
            (84..=85, _) => 2,
            (86..=87, _) => 1,
            (88..=92, _) | (93.., AirOrOxygen::Air) => 0,
            (93..=94, AirOrOxygen::Oxygen) => 1,
            (95..=96, AirOrOxygen::Oxygen) => 2,
            (97.., AirOrOxygen::Oxygen) => 3,
        },
    }
}

/// NEWS2 trigger level, ordered from least to most urgent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Trigger {
    /// Aggregate score 0.
    None,
    /// Aggregate score 1 to 4, with no single parameter scoring 3.
    Low,
    /// Aggregate score 3 or 4, with a single parameter scoring 3.
    SingleRed,
    /// Aggregate score 5 or 6: the urgent response threshold.
    Medium,
    /// Aggregate score 7 or more: the emergency response threshold.
    High,
}

impl Trigger {
    /// The clinical risk.
    pub const fn clinical_risk(self) -> ClinicalRisk {
        match self {
            Self::None | Self::Low => ClinicalRisk::Low,
            Self::SingleRed => ClinicalRisk::LowMedium,
            Self::Medium => ClinicalRisk::Medium,
            Self::High => ClinicalRisk::High,
        }
    }

    /// The recommended minimum frequency of monitoring.
    pub const fn monitoring_frequency(self) -> MonitoringFrequency {
        match self {
            Self::None => MonitoringFrequency::TwelveHourly,
            Self::Low => MonitoringFrequency::FourToSixHourly,
            Self::SingleRed | Self::Medium => MonitoringFrequency::Hourly,
            Self::High => MonitoringFrequency::Continuous,
        }
    }

    /// A short English summary of the recommended clinical response.
    ///
    /// Responses should be reviewed and agreed locally.
    pub const fn clinical_response(self) -> &'static str {
        match self {
            Self::None => "Continue routine monitoring.",
            Self::Low => {
                "Assessment by a registered nurse, to decide on a change to frequency of monitoring or escalation of care."
            }
            Self::SingleRed => {
                "Urgent review by a ward-based doctor, to determine the cause, and to decide on a change to frequency of monitoring or escalation of care."
            }
            Self::Medium => {
                "Urgent review by a ward-based doctor or acute team nurse, to decide on escalation to a critical care team."
            }
            Self::High => {
                "Emergency assessment by a critical care team, usually leading to transfer to a higher-dependency care area."
            }
        }
    }
}

/// Clinical risk, ordered from lowest to highest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ClinicalRisk {
    /// Low.
    Low,
    /// Low to medium.
    LowMedium,
    /// Medium.
    Medium,
    /// High.
    High,
}

impl fmt::Display for ClinicalRisk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Low => "low",
            Self::LowMedium => "low to medium",
            Self::Medium => "medium",
            Self::High => "high",
        })
    }
}

/// Minimum frequency of monitoring, ordered from least to most frequent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MonitoringFrequency {
    /// At least every 12 hours.
    TwelveHourly,
    /// At least every 4 to 6 hours.
    FourToSixHourly,
    /// At least every hour.
    Hourly,
    /// Continuous monitoring of vital signs.
    Continuous,
}
