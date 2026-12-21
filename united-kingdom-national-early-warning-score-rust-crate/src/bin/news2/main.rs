//! `news2`: the command-line program for the United Kingdom National Early
//! Warning Score (NEWS2).
//!
//! It is built only with the crate's `cli` feature, so the library stays
//! `no_std` and free of required dependencies. Its two subcommands are:
//!
//! - `news2 score` scores one set of observations, using the library's
//!   [`Observations::score`](news2::Observations::score).
//! - `news2 generate` makes random, synthetic observations with their scores,
//!   for testing other software. See the [`random`] module.
//!
//! # Install
//!
//! ```sh
//! cargo install united-kingdom-national-early-warning-score --features cli
//! ```
//!
//! # Score one set of observations
//!
//! Every measurement is required, as in the library: a missing measurement is
//! never scored as normal.
//!
//! ```sh
//! news2 score --respiration-rate 22 --oxygen-saturation 95 \
//!   --oxygen-saturation-scale scale1 --air-or-oxygen oxygen \
//!   --systolic-blood-pressure 105 --pulse-rate 112 \
//!   --consciousness alert --temperature 38.4
//! ```
//!
//! ```text
//! Respiration rate        2
//! Oxygen saturation       1
//! Air or oxygen           2
//! Systolic blood pressure 1
//! Pulse rate              2
//! Consciousness           0
//! Temperature             1
//! Aggregate               9
//! Trigger                 high
//! Clinical risk           high
//! Minimum monitoring      continuous
//! Response                Emergency assessment by a critical care team, usually leading to transfer to a higher-dependency care area.
//! ```
//!
//! Add `--format json` for one JSON object, described in the [`output`] module.
//!
//! A measurement the library cannot score is refused, with exit status 1:
//!
//! ```sh
//! news2 score ... --temperature 98.6
//! # error: temperature 98.6 °C is outside 10.0 to 50.0 °C
//! ```
//!
//! # Generate synthetic observations
//!
//! ```sh
//! # Ten sets as CSV. A seed is chosen and printed to standard error.
//! news2 generate
//!
//! # A repeatable thousand sets: the same seed gives the same output, in every release.
//! news2 generate --count 1000 --seed 42 > synthetic.csv
//!
//! # JSON Lines: one object per set.
//! news2 generate --count 5 --seed 42 --format json
//!
//! # Only the sets that trigger an emergency response. Column 11 is the trigger.
//! news2 generate --count 1000 --seed 42 | awk -F, '$11 == "high"'
//! ```
//!
//! ```text
//! $ news2 generate --count 3 --seed 1
//! description,respiration_rate,oxygen_saturation,oxygen_saturation_scale,air_or_oxygen,systolic_blood_pressure,pulse_rate,consciousness,temperature,aggregate,trigger
//! synthetic 1,31,86,scale1,oxygen,159,82,alert,37.2,8,high
//! synthetic 2,20,99,scale1,oxygen,81,70,alert,36.1,5,medium
//! synthetic 3,30,100,scale1,oxygen,158,72,confusion,39.8,10,high
//! ```
//!
//! The CSV has the columns of the specification's `spec/test-vectors.csv`, so
//! generated rows can be checked by the same code as the test vectors.
//!
//! # Exit status
//!
//! - 0: success. Also when the reader of the output closes early, as `head` does.
//! - 1: a measurement cannot be scored, or the output cannot be written.
//! - 2: the arguments are wrong, for example a missing or misspelled option.
//!
//! # Safety
//!
//! This program is an aid to clinical assessment, not a substitute for
//! competent clinical judgement, and is not a certified medical device.
//! Generated observations are synthetic, not patient data.
//!
//! # Code layout
//!
//! - [`cli`]: the arguments, parsed by `clap`.
//! - [`output`]: text, CSV, and JSON output.
//! - [`random`]: the random number generator, and random observations.

mod cli;
mod output;
mod random;

use std::fmt;
use std::io::{self, BufWriter, Write as _};
use std::process::ExitCode;

use clap::Parser as _;
use united_kingdom_national_early_warning_score as news2;

use cli::{Cli, Command, GenerateFormat, ScoreFormat};
use output::Scored;
use random::SplitMix64;

fn main() -> ExitCode {
    // Clap prints its own message and exits with status 2 on a usage error.
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader stopped early, as in `news2 generate | head`. That is
        // not a failure, so stop quietly.
        Err(Error::Io(e)) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Why the program failed after its arguments were parsed.
#[derive(Debug)]
enum Error {
    /// A measurement the library refuses to score.
    Measurement(news2::Error),
    /// The output could not be written.
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Measurement(e) => e.fmt(f),
            Self::Io(e) => e.fmt(f),
        }
    }
}

impl From<news2::Error> for Error {
    fn from(e: news2::Error) -> Self {
        Self::Measurement(e)
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Runs one subcommand, writing its output to standard output.
fn run(cli: Cli) -> Result<(), Error> {
    // Buffered, and written as it goes, so a large `--count` uses little
    // memory and output starts at once.
    let mut out = BufWriter::new(io::stdout().lock());
    match cli.command {
        Command::Score(args) => {
            let scored = Scored::new(args.observations()?);
            match args.format {
                ScoreFormat::Text => output::write_text(&mut out, &scored)?,
                ScoreFormat::Json => output::write_json_line(&mut out, &scored)?,
            }
        }
        Command::Generate(args) => {
            let seed = args.seed.unwrap_or_else(|| {
                let seed = random::seed_from_clock();
                // Standard error, so the output stays clean, and the run can
                // be repeated with `--seed`.
                eprintln!("seed: {seed}");
                seed
            });
            let mut rng = SplitMix64::new(seed);
            if args.format == GenerateFormat::Csv {
                output::write_csv_header(&mut out)?;
            }
            for n in 1..=args.count {
                let scored = Scored::new(random::observations(&mut rng));
                match args.format {
                    GenerateFormat::Csv => output::write_csv_row(&mut out, n, &scored)?,
                    GenerateFormat::Json => output::write_json_line(&mut out, &scored)?,
                }
            }
        }
    }
    // Dropping a BufWriter hides write errors, so flush explicitly.
    out.flush()?;
    Ok(())
}
