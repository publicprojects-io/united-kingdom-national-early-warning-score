//! Command-line arguments, parsed by `clap`.
//!
//! The doc comments on these items are also the program's `--help` text:
//! the first paragraph is the short help (`-h`), and the whole comment is the
//! long help (`--help`).

use clap::{Args, Parser, Subcommand, ValueEnum};
use united_kingdom_national_early_warning_score as news2;

/// United Kingdom National Early Warning Score (NEWS2) calculator.
///
/// Score a patient's vital signs, and get the aggregate score, clinical risk,
/// trigger, and minimum monitoring frequency. Or generate synthetic
/// observations for testing.
///
/// NEWS2 is for adults aged 16 or over, not in pregnancy. This program is an
/// aid to clinical assessment, not a substitute for competent clinical
/// judgement. Any clinical concern should prompt urgent review, whatever the
/// score.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// The subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Score one set of observations.
    ///
    /// Every measurement is required: a missing measurement is never scored
    /// as normal.
    #[command(after_long_help = SCORE_EXAMPLES)]
    Score(ScoreArgs),

    /// Generate random synthetic observations, with their scores, for testing.
    ///
    /// The output is synthetic, not patient data, and is not physiologically
    /// consistent. Each measurement is normal about half the time, and
    /// otherwise anywhere in a range that reaches every scoring band, so the
    /// output covers every trigger level.
    #[command(after_long_help = GENERATE_EXAMPLES)]
    Generate(GenerateArgs),
}

const SCORE_EXAMPLES: &str = "\
Examples:
  Score a patient on oxygen, with raised respiration, pulse, and temperature:
    news2 score --respiration-rate 22 --oxygen-saturation 95 \\
      --oxygen-saturation-scale scale1 --air-or-oxygen oxygen \\
      --systolic-blood-pressure 105 --pulse-rate 112 \\
      --consciousness alert --temperature 38.4

  The same, as one JSON object, for another program to read:
    news2 score ... --format json";

const GENERATE_EXAMPLES: &str = "\
Examples:
  Ten sets as CSV. A seed is chosen and printed to standard error:
    news2 generate

  A repeatable thousand sets. The same seed gives the same output, in every release:
    news2 generate --count 1000 --seed 42 > synthetic.csv

  JSON Lines, one object per set:
    news2 generate --count 5 --seed 42 --format json

  Only the sets that trigger an emergency response. Column 11 is the trigger:
    news2 generate --count 1000 --seed 42 | awk -F, '$11 == \"high\"'";

/// The measurements for `news2 score`.
#[derive(Debug, Args)]
pub struct ScoreArgs {
    /// Breaths per minute.
    #[arg(long, value_name = "BREATHS")]
    pub respiration_rate: u16,

    /// Oxygen saturation (SpO₂), in percent: 0 to 100.
    #[arg(long, value_name = "PERCENT")]
    pub oxygen_saturation: u8,

    /// Which scale scores the oxygen saturation. There is no default, so the
    /// choice is always explicit.
    #[arg(long, value_enum)]
    pub oxygen_saturation_scale: Scale,

    /// Breathing air or supplemental oxygen.
    #[arg(long, value_enum)]
    pub air_or_oxygen: Gas,

    /// Systolic blood pressure, in mmHg.
    #[arg(long, value_name = "MMHG")]
    pub systolic_blood_pressure: u16,

    /// Heart beats per minute.
    #[arg(long, value_name = "BEATS")]
    pub pulse_rate: u16,

    /// Level of consciousness, on the ACVPU scale.
    #[arg(long, value_enum)]
    pub consciousness: Acvpu,

    /// Body temperature, in degrees Celsius: 10.0 to 50.0. Rounds to the
    /// nearest 0.1. Fahrenheit readings are refused.
    #[arg(long, value_name = "CELSIUS")]
    pub temperature: f64,

    /// Output format.
    #[arg(long, value_enum, default_value_t = ScoreFormat::Text)]
    pub format: ScoreFormat,
}

impl ScoreArgs {
    /// The observations, checked by the library.
    ///
    /// # Errors
    ///
    /// Returns an error if the oxygen saturation is above 100%, or the
    /// temperature is outside 10.0 to 50.0 °C.
    pub fn observations(&self) -> Result<news2::Observations, news2::Error> {
        Ok(news2::Observations {
            respiration_rate: self.respiration_rate,
            oxygen_saturation: news2::OxygenSaturation::new(self.oxygen_saturation)?,
            oxygen_saturation_scale: self.oxygen_saturation_scale.into(),
            air_or_oxygen: self.air_or_oxygen.into(),
            systolic_blood_pressure: self.systolic_blood_pressure,
            pulse_rate: self.pulse_rate,
            consciousness: self.consciousness.into(),
            temperature: news2::Temperature::from_celsius(self.temperature)?,
        })
    }
}

/// The options for `news2 generate`.
#[derive(Debug, Args)]
pub struct GenerateArgs {
    /// How many sets of observations.
    #[arg(long, short = 'n', default_value_t = 10)]
    pub count: u64,

    /// Seed, for repeatable output. Without one, a seed is chosen from the
    /// clock and printed to standard error.
    #[arg(long)]
    pub seed: Option<u64>,

    /// Output format.
    #[arg(long, value_enum, default_value_t = GenerateFormat::Csv)]
    pub format: GenerateFormat,
}

// The value enums below mirror the library's enums. The library does not
// depend on clap, so it cannot derive `ValueEnum` itself. The doc comment on
// each variant is its description in `--help`.

/// Oxygen saturation scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Scale {
    /// The usual scale, for most patients.
    Scale1,
    /// Only for a prescribed target of 88–92%, in confirmed hypercapnic
    /// respiratory failure, as directed by a competent clinician.
    Scale2,
}

/// Breathing air or supplemental oxygen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Gas {
    /// Breathing air.
    Air,
    /// Receiving supplemental oxygen.
    Oxygen,
}

/// Level of consciousness, on the ACVPU scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Acvpu {
    /// Fully awake, without new confusion. Chronic confusion is alert.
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

/// Output format of `news2 score`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ScoreFormat {
    /// Aligned, readable text.
    Text,
    /// One JSON object.
    Json,
}

/// Output format of `news2 generate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum GenerateFormat {
    /// CSV with a header row, in the columns of spec/test-vectors.csv.
    Csv,
    /// JSON Lines: one JSON object per line.
    Json,
}

impl From<Scale> for news2::OxygenSaturationScale {
    fn from(value: Scale) -> Self {
        match value {
            Scale::Scale1 => Self::Scale1,
            Scale::Scale2 => Self::Scale2,
        }
    }
}

impl From<Gas> for news2::AirOrOxygen {
    fn from(value: Gas) -> Self {
        match value {
            Gas::Air => Self::Air,
            Gas::Oxygen => Self::Oxygen,
        }
    }
}

impl From<Acvpu> for news2::Consciousness {
    fn from(value: Acvpu) -> Self {
        match value {
            Acvpu::Alert => Self::Alert,
            Acvpu::Confusion => Self::Confusion,
            Acvpu::Voice => Self::Voice,
            Acvpu::Pain => Self::Pain,
            Acvpu::Unresponsive => Self::Unresponsive,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory as _;

    /// Clap's own consistency checks: duplicate names, bad defaults, and so on.
    #[test]
    fn arguments_are_consistent() {
        Cli::command().debug_assert();
    }

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(["news2"].iter().chain(args))
    }

    const README_EXAMPLE: [&str; 17] = [
        "score",
        "--respiration-rate",
        "22",
        "--oxygen-saturation",
        "95",
        "--oxygen-saturation-scale",
        "scale1",
        "--air-or-oxygen",
        "oxygen",
        "--systolic-blood-pressure",
        "105",
        "--pulse-rate",
        "112",
        "--consciousness",
        "alert",
        "--temperature",
        "38.4",
    ];

    #[test]
    fn score_arguments_become_observations() {
        let Command::Score(args) = parse(&README_EXAMPLE).unwrap().command else {
            panic!("not score");
        };
        assert_eq!(args.format, ScoreFormat::Text);
        let observations = args.observations().unwrap();
        assert_eq!(observations.score().aggregate(), 9);
    }

    #[test]
    fn every_measurement_is_required() {
        // Drop each option and its value in turn.
        for i in (1..README_EXAMPLE.len()).step_by(2) {
            let mut args = README_EXAMPLE.to_vec();
            args.drain(i..i + 2);
            let error = parse(&args).unwrap_err();
            assert_eq!(
                error.kind(),
                clap::error::ErrorKind::MissingRequiredArgument,
                "{}",
                README_EXAMPLE[i]
            );
        }
    }

    #[test]
    fn invalid_measurements_are_refused() {
        let mut args = README_EXAMPLE.to_vec();
        args[16] = "98.6";
        let Command::Score(score) = parse(&args).unwrap().command else {
            panic!("not score");
        };
        assert!(score.observations().is_err());

        let mut args = README_EXAMPLE.to_vec();
        args[4] = "101";
        let Command::Score(score) = parse(&args).unwrap().command else {
            panic!("not score");
        };
        assert!(score.observations().is_err());
    }

    #[test]
    fn generate_has_defaults() {
        let Command::Generate(args) = parse(&["generate"]).unwrap().command else {
            panic!("not generate");
        };
        assert_eq!(args.count, 10);
        assert_eq!(args.seed, None);
        assert_eq!(args.format, GenerateFormat::Csv);

        let Command::Generate(args) =
            parse(&["generate", "-n", "3", "--seed", "7", "--format", "json"])
                .unwrap()
                .command
        else {
            panic!("not generate");
        };
        assert_eq!(
            (args.count, args.seed, args.format),
            (3, Some(7), GenerateFormat::Json)
        );
    }
}
