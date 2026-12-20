# united-kingdom-national-early-warning-score

Rust calculator for the United Kingdom National Early Warning Score (NEWS2): score a patient's vital signs, and get the aggregate score, clinical risk, trigger, and monitoring frequency.

- Every scoring band is tested against the Royal College of Physicians chart.
- `no_std`, no unsafe code, no required dependencies.
- Optional `serde` feature.

## Example

```rust
use united_kingdom_national_early_warning_score::*;

let observations = Observations {
    respiration_rate: 22,
    oxygen_saturation: OxygenSaturation::new(95)?,
    oxygen_saturation_scale: OxygenSaturationScale::Scale1,
    air_or_oxygen: AirOrOxygen::Oxygen,
    systolic_blood_pressure: 105,
    pulse_rate: 112,
    consciousness: Consciousness::Alert,
    temperature: Temperature::from_celsius(38.4)?,
};

let score = observations.score();
assert_eq!(score.respiration_rate, 2);
assert_eq!(score.aggregate(), 9);
assert_eq!(score.trigger(), Trigger::High);
assert_eq!(score.trigger().clinical_risk(), ClinicalRisk::High);
assert_eq!(score.trigger().monitoring_frequency(), MonitoringFrequency::Continuous);
# Ok::<(), Error>(())
```

## Scoring

| Parameter | 3 | 2 | 1 | 0 | 1 | 2 | 3 |
|---|---|---|---|---|---|---|---|
| Respiration rate (per minute) | ≤8 | | 9–11 | 12–20 | | 21–24 | ≥25 |
| SpO₂ Scale 1 (%) | ≤91 | 92–93 | 94–95 | ≥96 | | | |
| SpO₂ Scale 2 (%) | ≤83 | 84–85 | 86–87 | 88–92, or ≥93 on air | 93–94 on oxygen | 95–96 on oxygen | ≥97 on oxygen |
| Air or oxygen | | Oxygen | | Air | | | |
| Systolic blood pressure (mmHg) | ≤90 | 91–100 | 101–110 | 111–219 | | | ≥220 |
| Pulse (per minute) | ≤40 | | 41–50 | 51–90 | 91–110 | 111–130 | ≥131 |
| Consciousness | | | | Alert | | | New confusion, voice, pain, unresponsive |
| Temperature (°C) | ≤35.0 | | 35.1–36.0 | 36.1–38.0 | 38.1–39.0 | ≥39.1 | |

## Triggers

| Trigger | Clinical risk | Minimum monitoring | Response |
|---|---|---|---|
| Aggregate 0 | Low | 12 hourly | Continue routine monitoring |
| Aggregate 1–4 | Low | 4–6 hourly | Assessment by a registered nurse |
| 3 in any single parameter | Low–medium | 1 hourly | Urgent review by a ward-based doctor |
| Aggregate 5–6 | Medium | 1 hourly | Urgent review by a ward-based doctor or acute team nurse |
| Aggregate 7 or more | High | Continuous | Emergency assessment by a critical care team |

When several triggers apply, `Score::trigger` returns the most urgent. `Score::has_red_score` always reports whether any single parameter scored 3. Responses should be reviewed and agreed locally.

## Using it correctly

- NEWS2 is for adults aged 16 or over. Do not use it for children under 16, or in pregnancy. It may be unreliable in patients with spinal cord injury.
- Use `Scale2` only for patients with a prescribed oxygen saturation target of 88–92%, with confirmed hypercapnic respiratory failure, on the decision of a competent clinician.
- Record confusion as `Confusion` when it is new, or when it is unclear whether it is new. Chronic confusion does not score.
- Temperature rounds to the nearest 0.1 °C. Values outside 10–50 °C are rejected, which catches Fahrenheit readings.
- Respiration rate, pulse rate, and systolic blood pressure are not checked for plausibility. Validate them before scoring.

## Safety

This crate is an aid to clinical assessment, not a substitute for competent clinical judgement. Any concern about a patient should prompt urgent clinical review, whatever the score. This crate is not a certified medical device. Anyone who deploys it is responsible for clinical safety and regulatory compliance.

## Acknowledgement

NEWS2 is copyright Royal College of Physicians: *[National Early Warning Score (NEWS) 2: Standardising the assessment of acute-illness severity in the NHS. Updated report of a working party.](https://www.rcp.ac.uk/media/a4ibkkbf/news2-final-report_0_0.pdf)* London: RCP, 2017. This crate is independent, and is not endorsed by the Royal College of Physicians or the NHS.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
