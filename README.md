# United Kingdom National Early Warning Score

Monorepo for the United Kingdom National Early Warning Score (NEWS2): a system for scoring the physiological measurements routinely recorded at a patient's bedside, to help identify acutely ill patients, including those with sepsis.

Website: <https://publicprojects.io/united-kingdom-national-early-warning-score/>

| Path | Purpose |
|---|---|
| [`spec/`](spec/index.md) | Specification, scoring bands, and language-neutral test vectors |
| [`website/`](website/index.html) | Project website, deployed to GitHub Pages by `.github/workflows/website.yml` |
| [`united-kingdom-national-early-warning-score-rust-crate/`](united-kingdom-national-early-warning-score-rust-crate/README.md) | Rust library crate [`united-kingdom-national-early-warning-score`](https://crates.io/crates/united-kingdom-national-early-warning-score), with the optional `news2` command-line program (`cli` feature) |

## Develop

```sh
bin/check
```

To add an implementation in another language, create a sibling directory, and test it with the CSV files in `spec/`.

## Safety

This software is an aid to clinical assessment, not a substitute for competent clinical judgement. It is not a certified medical device. Anyone who deploys it is responsible for clinical safety and regulatory compliance.

## Acknowledgement

NEWS2 is copyright Royal College of Physicians: *National Early Warning Score (NEWS) 2: Standardising the assessment of acute-illness severity in the NHS. Updated report of a working party.* London: RCP, 2017. This project is independent, and is not endorsed by the Royal College of Physicians or the NHS.
