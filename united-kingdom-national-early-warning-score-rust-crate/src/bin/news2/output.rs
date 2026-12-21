//! Text, CSV, and JSON output.
//!
//! # Text
//!
//! For people: one aligned line for each parameter's score, then the
//! aggregate, trigger, clinical risk, minimum monitoring, and response.
//!
//! # CSV
//!
//! A header row, then one row for each set of observations, in the columns of
//! the specification's `spec/test-vectors.csv`:
//!
//! ```text
//! description,respiration_rate,oxygen_saturation,oxygen_saturation_scale,air_or_oxygen,systolic_blood_pressure,pulse_rate,consciousness,temperature,aggregate,trigger
//! synthetic 1,31,86,scale1,oxygen,159,82,alert,37.2,8,high
//! ```
//!
//! Names are spelled as in the specification: `scale1`, `oxygen`,
//! `confusion`, `single_red`, and so on. Temperature always has one decimal.
//!
//! # JSON
//!
//! One object for each set of observations, on one line, so that `generate`
//! writes JSON Lines. It uses the library's `serde` names. Pretty-printed:
//!
//! ```json
//! {
//!   "observations": {
//!     "respiration_rate": 22,
//!     "oxygen_saturation": 95,
//!     "oxygen_saturation_scale": "scale1",
//!     "air_or_oxygen": "oxygen",
//!     "systolic_blood_pressure": 105,
//!     "pulse_rate": 112,
//!     "consciousness": "alert",
//!     "temperature": 38.4
//!   },
//!   "score": {
//!     "respiration_rate": 2,
//!     "oxygen_saturation": 1,
//!     "air_or_oxygen": 2,
//!     "systolic_blood_pressure": 1,
//!     "pulse_rate": 2,
//!     "consciousness": 0,
//!     "temperature": 1
//!   },
//!   "aggregate": 9,
//!   "has_red_score": false,
//!   "trigger": "high",
//!   "clinical_risk": "high",
//!   "monitoring_frequency": "continuous",
//!   "clinical_response": "Emergency assessment by a critical care team, usually leading to transfer to a higher-dependency care area."
//! }
//! ```
//!
//! The `observations` object reads back into the library's
//! [`Observations`](news2::Observations) with `serde`.

use std::io::{self, Write};

use serde::Serialize;
use united_kingdom_national_early_warning_score as news2;

/// One set of observations with everything the library says about it.
///
/// This is the JSON object, and the source of the text and CSV output, so
/// every format reports the same results.
#[derive(Debug, Serialize)]
pub struct Scored {
    /// The measurements.
    pub observations: news2::Observations,
    /// Each parameter's score.
    pub score: news2::Score,
    /// The aggregate score: 0 to 20.
    pub aggregate: u8,
    /// Whether any single parameter scored 3.
    pub has_red_score: bool,
    /// The most urgent trigger reached.
    pub trigger: news2::Trigger,
    /// The clinical risk of the trigger.
    pub clinical_risk: news2::ClinicalRisk,
    /// The minimum monitoring frequency of the trigger.
    pub monitoring_frequency: news2::MonitoringFrequency,
    /// The recommended clinical response, in English.
    pub clinical_response: &'static str,
}

impl Scored {
    /// Scores the observations.
    pub fn new(observations: news2::Observations) -> Self {
        let score = observations.score();
        let trigger = score.trigger();
        Self {
            observations,
            score,
            aggregate: score.aggregate(),
            has_red_score: score.has_red_score(),
            trigger,
            clinical_risk: trigger.clinical_risk(),
            monitoring_frequency: trigger.monitoring_frequency(),
            clinical_response: trigger.clinical_response(),
        }
    }
}

/// The width of the label column in text output: the longest label, plus one.
const LABEL_WIDTH: usize = "Systolic blood pressure ".len();

/// Writes the text output.
pub fn write_text(out: &mut impl Write, s: &Scored) -> io::Result<()> {
    let p = &s.score;
    for (label, value) in [
        ("Respiration rate", p.respiration_rate),
        ("Oxygen saturation", p.oxygen_saturation),
        ("Air or oxygen", p.air_or_oxygen),
        ("Systolic blood pressure", p.systolic_blood_pressure),
        ("Pulse rate", p.pulse_rate),
        ("Consciousness", p.consciousness),
        ("Temperature", p.temperature),
        ("Aggregate", s.aggregate),
    ] {
        writeln!(out, "{label:<LABEL_WIDTH$}{value}")?;
    }
    for (label, value) in [
        ("Trigger", trigger_name(s.trigger)),
        ("Clinical risk", &s.clinical_risk.to_string()),
        (
            "Minimum monitoring",
            monitoring_name(s.monitoring_frequency),
        ),
        ("Response", s.clinical_response),
    ] {
        writeln!(out, "{label:<LABEL_WIDTH$}{value}")?;
    }
    Ok(())
}

/// The CSV header row, as in `spec/test-vectors.csv`.
pub const CSV_HEADER: &str = "description,respiration_rate,oxygen_saturation,oxygen_saturation_scale,air_or_oxygen,systolic_blood_pressure,pulse_rate,consciousness,temperature,aggregate,trigger";

/// Writes the CSV header row.
pub fn write_csv_header(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "{CSV_HEADER}")
}

/// Writes one CSV row, described as `synthetic {n}`.
///
/// No field can contain a comma or a quote, so no field needs quoting.
pub fn write_csv_row(out: &mut impl Write, n: u64, s: &Scored) -> io::Result<()> {
    let o = &s.observations;
    writeln!(
        out,
        "synthetic {n},{},{},{},{},{},{},{},{:.1},{},{}",
        o.respiration_rate,
        o.oxygen_saturation.percent(),
        match o.oxygen_saturation_scale {
            news2::OxygenSaturationScale::Scale1 => "scale1",
            news2::OxygenSaturationScale::Scale2 => "scale2",
        },
        match o.air_or_oxygen {
            news2::AirOrOxygen::Air => "air",
            news2::AirOrOxygen::Oxygen => "oxygen",
        },
        o.systolic_blood_pressure,
        o.pulse_rate,
        match o.consciousness {
            news2::Consciousness::Alert => "alert",
            news2::Consciousness::Confusion => "confusion",
            news2::Consciousness::Voice => "voice",
            news2::Consciousness::Pain => "pain",
            news2::Consciousness::Unresponsive => "unresponsive",
        },
        o.temperature.celsius(),
        s.aggregate,
        trigger_name(s.trigger),
    )
}

/// Writes one JSON object, and a newline.
pub fn write_json_line(out: &mut impl Write, s: &Scored) -> io::Result<()> {
    serde_json::to_writer(&mut *out, s)?;
    writeln!(out)
}

/// The trigger, spelled as in `spec/test-vectors.csv` and the library's `serde` names.
fn trigger_name(trigger: news2::Trigger) -> &'static str {
    match trigger {
        news2::Trigger::None => "none",
        news2::Trigger::Low => "low",
        news2::Trigger::SingleRed => "single_red",
        news2::Trigger::Medium => "medium",
        news2::Trigger::High => "high",
    }
}

/// The minimum monitoring frequency, as in the RCP chart.
fn monitoring_name(frequency: news2::MonitoringFrequency) -> &'static str {
    match frequency {
        news2::MonitoringFrequency::TwelveHourly => "12 hourly",
        news2::MonitoringFrequency::FourToSixHourly => "4 to 6 hourly",
        news2::MonitoringFrequency::Hourly => "hourly",
        news2::MonitoringFrequency::Continuous => "continuous",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The crate README's example: aggregate 9, trigger high.
    fn example() -> Scored {
        Scored::new(news2::Observations {
            respiration_rate: 22,
            oxygen_saturation: news2::OxygenSaturation::new(95).unwrap(),
            oxygen_saturation_scale: news2::OxygenSaturationScale::Scale1,
            air_or_oxygen: news2::AirOrOxygen::Oxygen,
            systolic_blood_pressure: 105,
            pulse_rate: 112,
            consciousness: news2::Consciousness::Alert,
            temperature: news2::Temperature::from_celsius(38.4).unwrap(),
        })
    }

    fn written(f: impl FnOnce(&mut Vec<u8>) -> io::Result<()>) -> String {
        let mut out = Vec::new();
        f(&mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn text() {
        assert_eq!(
            written(|out| write_text(out, &example())),
            "\
Respiration rate        2
Oxygen saturation       1
Air or oxygen           2
Systolic blood pressure 1
Pulse rate              2
Consciousness           0
Temperature             1
Aggregate               9
Trigger                 high
Clinical risk           high
Minimum monitoring      continuous
Response                Emergency assessment by a critical care team, usually leading to transfer to a higher-dependency care area.
"
        );
    }

    #[test]
    fn csv() {
        assert_eq!(written(write_csv_header), format!("{CSV_HEADER}\n"));
        assert_eq!(
            written(|out| write_csv_row(out, 3, &example())),
            "synthetic 3,22,95,scale1,oxygen,105,112,alert,38.4,9,high\n"
        );
    }

    #[test]
    fn csv_temperature_always_has_one_decimal() {
        let mut scored = example();
        scored.observations.temperature = news2::Temperature::from_celsius(37.0).unwrap();
        let row = written(|out| write_csv_row(out, 1, &scored));
        assert!(row.contains(",37.0,"), "{row}");
    }

    #[test]
    fn json_is_one_line_and_reads_back() {
        let json = written(|out| write_json_line(out, &example()));
        assert_eq!(json.lines().count(), 1);
        assert!(json.ends_with('\n'));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["aggregate"], 9);
        assert_eq!(value["has_red_score"], false);
        assert_eq!(value["trigger"], "high");
        assert_eq!(value["clinical_risk"], "high");
        assert_eq!(value["monitoring_frequency"], "continuous");
        assert_eq!(value["score"]["respiration_rate"], 2);
        let observations: news2::Observations =
            serde_json::from_value(value["observations"].clone()).unwrap();
        assert_eq!(observations, example().observations);
    }

    #[test]
    fn trigger_names_match_serde() {
        for trigger in [
            news2::Trigger::None,
            news2::Trigger::Low,
            news2::Trigger::SingleRed,
            news2::Trigger::Medium,
            news2::Trigger::High,
        ] {
            assert_eq!(
                serde_json::to_value(trigger).unwrap(),
                trigger_name(trigger)
            );
        }
    }
}
