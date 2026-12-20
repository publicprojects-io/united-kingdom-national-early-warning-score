//! Checks the crate against the language-neutral data in `spec/`.

use united_kingdom_national_early_warning_score::*;

const BANDS: &str = include_str!("../../spec/bands.csv");
const VECTORS: &str = include_str!("../../spec/test-vectors.csv");

fn rows(csv: &str) -> impl Iterator<Item = Vec<&str>> {
    csv.lines().skip(1).map(|line| line.split(',').collect())
}

fn normal() -> Observations {
    Observations {
        respiration_rate: 16,
        oxygen_saturation: OxygenSaturation::new(98).unwrap(),
        oxygen_saturation_scale: OxygenSaturationScale::Scale1,
        air_or_oxygen: AirOrOxygen::Air,
        systolic_blood_pressure: 120,
        pulse_rate: 70,
        consciousness: Consciousness::Alert,
        temperature: Temperature::from_celsius(37.0).unwrap(),
    }
}

/// The score of the single band in the specification that contains the value.
fn expected(parameter: &str, gas: &str, value: f64) -> u8 {
    let scores: Vec<u8> = rows(BANDS)
        .filter(|r| r[0] == parameter && (r[1].is_empty() || r[1] == gas))
        .filter(|r| r[2].is_empty() || value >= r[2].parse().unwrap())
        .filter(|r| r[3].is_empty() || value <= r[3].parse().unwrap())
        .map(|r| r[4].parse().unwrap())
        .collect();
    assert_eq!(scores.len(), 1, "{parameter} {gas} {value}: {scores:?}");
    scores[0]
}

#[test]
fn every_rate_and_pressure_matches_its_band() {
    for n in 0..=400u16 {
        let score = Observations {
            respiration_rate: n,
            systolic_blood_pressure: n,
            pulse_rate: n,
            ..normal()
        }
        .score();
        let value = f64::from(n);
        assert_eq!(
            score.respiration_rate,
            expected("respiration_rate", "", value)
        );
        assert_eq!(
            score.systolic_blood_pressure,
            expected("systolic_blood_pressure", "", value)
        );
        assert_eq!(score.pulse_rate, expected("pulse_rate", "", value));
    }
}

#[test]
fn every_oxygen_saturation_matches_its_band() {
    for percent in 0..=100u8 {
        for (gas, air_or_oxygen) in [("air", AirOrOxygen::Air), ("oxygen", AirOrOxygen::Oxygen)] {
            for (parameter, oxygen_saturation_scale) in [
                ("oxygen_saturation_scale1", OxygenSaturationScale::Scale1),
                ("oxygen_saturation_scale2", OxygenSaturationScale::Scale2),
            ] {
                let score = Observations {
                    oxygen_saturation: OxygenSaturation::new(percent).unwrap(),
                    oxygen_saturation_scale,
                    air_or_oxygen,
                    ..normal()
                }
                .score();
                assert_eq!(
                    score.oxygen_saturation,
                    expected(parameter, gas, f64::from(percent)),
                    "{parameter} {gas} {percent}"
                );
            }
        }
    }
}

#[test]
fn every_temperature_matches_its_band() {
    for tenths in 100..=500u16 {
        let celsius = f64::from(tenths) / 10.0;
        let temperature = Temperature::from_celsius(celsius).unwrap();
        assert_eq!(temperature.celsius(), celsius);
        let score = Observations {
            temperature,
            ..normal()
        }
        .score();
        assert_eq!(
            score.temperature,
            expected("temperature", "", celsius),
            "{celsius}"
        );
    }
}

#[test]
fn vectors_match() {
    for r in rows(VECTORS) {
        let score = Observations {
            respiration_rate: r[1].parse().unwrap(),
            oxygen_saturation: OxygenSaturation::new(r[2].parse().unwrap()).unwrap(),
            oxygen_saturation_scale: match r[3] {
                "scale1" => OxygenSaturationScale::Scale1,
                "scale2" => OxygenSaturationScale::Scale2,
                other => panic!("{other}"),
            },
            air_or_oxygen: match r[4] {
                "air" => AirOrOxygen::Air,
                "oxygen" => AirOrOxygen::Oxygen,
                other => panic!("{other}"),
            },
            systolic_blood_pressure: r[5].parse().unwrap(),
            pulse_rate: r[6].parse().unwrap(),
            consciousness: match r[7] {
                "alert" => Consciousness::Alert,
                "confusion" => Consciousness::Confusion,
                "voice" => Consciousness::Voice,
                "pain" => Consciousness::Pain,
                "unresponsive" => Consciousness::Unresponsive,
                other => panic!("{other}"),
            },
            temperature: Temperature::from_celsius(r[8].parse().unwrap()).unwrap(),
        }
        .score();
        let trigger = match r[10] {
            "none" => Trigger::None,
            "low" => Trigger::Low,
            "single_red" => Trigger::SingleRed,
            "medium" => Trigger::Medium,
            "high" => Trigger::High,
            other => panic!("{other}"),
        };
        assert_eq!(score.aggregate(), r[9].parse::<u8>().unwrap(), "{}", r[0]);
        assert_eq!(score.trigger(), trigger, "{}", r[0]);
    }
}

#[test]
fn triggers_give_risk_and_monitoring() {
    use ClinicalRisk as R;
    use MonitoringFrequency as F;
    for (trigger, risk, frequency) in [
        (Trigger::None, R::Low, F::TwelveHourly),
        (Trigger::Low, R::Low, F::FourToSixHourly),
        (Trigger::SingleRed, R::LowMedium, F::Hourly),
        (Trigger::Medium, R::Medium, F::Hourly),
        (Trigger::High, R::High, F::Continuous),
    ] {
        assert_eq!(trigger.clinical_risk(), risk);
        assert_eq!(trigger.monitoring_frequency(), frequency);
    }
}

#[test]
fn invalid_measurements_are_rejected() {
    assert!(OxygenSaturation::new(101).is_err());
    for celsius in [98.6, 9.9, 50.1, -1.0, f64::NAN, f64::INFINITY] {
        assert!(Temperature::from_celsius(celsius).is_err(), "{celsius}");
    }
}

#[test]
fn temperature_rounds_to_nearest_tenth() {
    for (input, output) in [(35.04, 35.0), (35.06, 35.1), (39.04, 39.0), (39.06, 39.1)] {
        assert_eq!(Temperature::from_celsius(input).unwrap().celsius(), output);
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_round_trips_and_validates() {
    let json = serde_json::to_string(&normal()).unwrap();
    assert!(
        json.contains(r#""oxygen_saturation_scale":"scale1""#),
        "{json}"
    );
    assert!(json.contains(r#""temperature":37.0"#), "{json}");
    assert_eq!(
        serde_json::from_str::<Observations>(&json).unwrap(),
        normal()
    );

    for (from, to) in [
        (r#""temperature":37.0"#, r#""temperature":98.6"#),
        (r#""oxygen_saturation":98"#, r#""oxygen_saturation":101"#),
        (r#","pulse_rate":70"#, ""),
    ] {
        let invalid = json.replace(from, to);
        assert_ne!(invalid, json);
        assert!(
            serde_json::from_str::<Observations>(&invalid).is_err(),
            "{invalid}"
        );
    }
}
