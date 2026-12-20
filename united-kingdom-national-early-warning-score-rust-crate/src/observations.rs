use core::fmt;

use crate::Score;

/// A measurement that cannot be scored.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// Oxygen saturation is above 100%.
    OxygenSaturationOutOfRange(u8),
    /// Temperature, in degrees Celsius, is not a number within 10.0 to 50.0.
    TemperatureOutOfRange(f64),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OxygenSaturationOutOfRange(percent) => {
                write!(f, "oxygen saturation {percent}% is above 100%")
            }
            Self::TemperatureOutOfRange(celsius) => {
                write!(f, "temperature {celsius} °C is outside 10.0 to 50.0 °C")
            }
        }
    }
}

impl core::error::Error for Error {}

/// Peripheral oxygen saturation (SpO₂), from 0% to 100%.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8", into = "u8"))]
pub struct OxygenSaturation(u8);

impl OxygenSaturation {
    /// Creates a saturation from a percentage.
    ///
    /// # Errors
    ///
    /// Returns an error if `percent` is above 100.
    pub const fn new(percent: u8) -> Result<Self, Error> {
        if percent > 100 {
            Err(Error::OxygenSaturationOutOfRange(percent))
        } else {
            Ok(Self(percent))
        }
    }

    /// The percentage.
    pub const fn percent(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for OxygenSaturation {
    type Error = Error;

    fn try_from(percent: u8) -> Result<Self, Error> {
        Self::new(percent)
    }
}

impl From<OxygenSaturation> for u8 {
    fn from(value: OxygenSaturation) -> Self {
        value.0
    }
}

/// Body temperature, held in tenths of a degree Celsius.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
pub struct Temperature(u16);

impl Temperature {
    /// Creates a temperature from degrees Celsius, rounded to the nearest 0.1.
    ///
    /// # Errors
    ///
    /// Returns an error if `celsius` is outside 10.0 to 50.0, or is not a
    /// number. This catches Fahrenheit readings.
    pub fn from_celsius(celsius: f64) -> Result<Self, Error> {
        if (10.0..=50.0).contains(&celsius) {
            // In range, so adding a half then truncating rounds to nearest.
            Ok(Self((celsius * 10.0 + 0.5) as u16))
        } else {
            Err(Error::TemperatureOutOfRange(celsius))
        }
    }

    /// Degrees Celsius.
    pub fn celsius(self) -> f64 {
        f64::from(self.0) / 10.0
    }

    pub(crate) const fn tenths(self) -> u16 {
        self.0
    }
}

impl TryFrom<f64> for Temperature {
    type Error = Error;

    fn try_from(celsius: f64) -> Result<Self, Error> {
        Self::from_celsius(celsius)
    }
}

impl From<Temperature> for f64 {
    fn from(value: Temperature) -> Self {
        value.celsius()
    }
}

/// Which chart scale scores the oxygen saturation.
///
/// There is deliberately no default, so that the choice is always explicit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum OxygenSaturationScale {
    /// The usual scale, for most patients.
    Scale1,
    /// For patients with a prescribed target of 88–92% because of confirmed
    /// hypercapnic respiratory failure. Use only as directed by a competent
    /// clinician.
    Scale2,
}

/// Whether the patient is breathing air or supplemental oxygen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum AirOrOxygen {
    /// Breathing air.
    Air,
    /// Receiving supplemental oxygen.
    Oxygen,
}

/// Level of consciousness, on the ACVPU scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Consciousness {
    /// Fully awake, without new confusion.
    Alert,
    /// New confusion, or confusion that might be new.
    Confusion,
    /// Responds to voice.
    Voice,
    /// Responds to pain.
    Pain,
    /// No response to voice or pain.
    Unresponsive,
}

/// One complete set of NEWS2 observations.
///
/// Every field is required: a missing measurement must not be scored as normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Observations {
    /// Breaths per minute.
    pub respiration_rate: u16,
    /// Oxygen saturation (SpO₂).
    pub oxygen_saturation: OxygenSaturation,
    /// Which scale scores the oxygen saturation.
    pub oxygen_saturation_scale: OxygenSaturationScale,
    /// Breathing air or supplemental oxygen.
    pub air_or_oxygen: AirOrOxygen,
    /// Systolic blood pressure in mmHg.
    pub systolic_blood_pressure: u16,
    /// Heart beats per minute.
    pub pulse_rate: u16,
    /// Level of consciousness.
    pub consciousness: Consciousness,
    /// Body temperature.
    pub temperature: Temperature,
}

impl Observations {
    /// Calculates the NEWS2 score.
    pub const fn score(&self) -> Score {
        Score::new(self)
    }
}
