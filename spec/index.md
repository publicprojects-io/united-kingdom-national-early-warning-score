# NEWS2 specification

Source: Royal College of Physicians. *National Early Warning Score (NEWS) 2: Standardising the assessment of acute-illness severity in the NHS. Updated report of a working party.* London: RCP, 2017. <https://www.rcp.ac.uk/media/a4ibkkbf/news2-final-report_0_0.pdf>

## Scoring (RCP Chart 1)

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

The aggregate score is the sum of all seven rows, using only one SpO₂ scale. The range is 0 to 20.

- Scale 1 is the default. Scale 2 is only for patients with a prescribed target of 88–92%, with hypercapnic respiratory failure confirmed by blood gas analysis, on the decision of a competent clinician.
- Confusion scores 3 when new. If it is unclear whether confusion is new, treat it as new. Chronic confusion does not score.

## Triggers (RCP Charts 2 and 4)

| Trigger | Clinical risk | Minimum monitoring | Response |
|---|---|---|---|
| Aggregate 0 | Low | 12 hourly | Continue routine monitoring |
| Aggregate 1–4 | Low | 4–6 hourly | Assessment by a registered nurse |
| 3 in any single parameter | Low–medium | 1 hourly | Urgent review by a ward-based doctor |
| Aggregate 5–6 | Medium | 1 hourly | Urgent review by a ward-based doctor or acute team nurse |
| Aggregate 7 or more | High | Continuous | Emergency assessment by a critical care team |

When several triggers apply, the most urgent wins: an aggregate of 5 or more outranks a single-parameter 3. Trigger levels and responses should be reviewed and agreed locally.

## Who NEWS2 is for

- Adults aged 16 or over. Do not use it for children under 16, or in pregnancy.
- It may be unreliable in patients with spinal cord injury, especially tetraplegia or high-level paraplegia.
- Any clinical concern should prompt urgent review, whatever the score.

## Implementation decisions

These are this project's decisions, not RCP rules.

- Temperature is held in tenths of a degree Celsius, because the chart's bands step by 0.1. Finer readings round to the nearest tenth before scoring.
- Temperatures outside 10.0–50.0 °C are rejected. This catches Fahrenheit readings, which would otherwise score as fever.
- SpO₂ above 100% is rejected.
- All parameters are required. A missing measurement is never scored as 0.

## Test data

- `bands.csv`: each scoring band, with inclusive limits. An empty limit is unbounded.
- `test-vectors.csv`: complete sets of synthetic observations, with expected scores and trigger.
