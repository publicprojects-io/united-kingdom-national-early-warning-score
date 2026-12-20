#![doc = include_str!("../README.md")]
#![no_std]

mod observations;
mod score;

pub use observations::{
    AirOrOxygen, Consciousness, Error, Observations, OxygenSaturation, OxygenSaturationScale,
    Temperature,
};
pub use score::{ClinicalRisk, MonitoringFrequency, Score, Trigger};
