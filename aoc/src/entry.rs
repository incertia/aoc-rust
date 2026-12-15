use core::time::Duration;
use std::path::Path;

use clap::{Parser, Subcommand};
use criterion::Criterion;
use regex::Regex;

use crate::{AdventRuntimeError, AdventYearSolver};

#[derive(Debug, Parser)]
struct AocArgs {
  #[command(subcommand)]
  command: AocCommand,
}

#[derive(Debug, Subcommand)]
enum AocCommand {
  /// run all implementations of the specified day
  Run {
    day: i64,
    /// only run implementations matching this regex
    filter: Option<String>,
  },

  /// benchmark implementations matching an optional regex
  Bench {
    filter: Option<String>,

    /// Use a reduced benchmark duration.
    #[arg(long)]
    fast: bool,
  },
}

pub fn aoc_main(solver: &AdventYearSolver) -> Result<(), AdventRuntimeError> {
  match AocArgs::parse().command {
    AocCommand::Run { day, filter } => {
      let filter = filter.as_deref().map(Regex::new).transpose()?;
      solver.run(day, filter.as_ref())
    }
    AocCommand::Bench { filter, fast } => {
      let mut criterion = Criterion::default();

      if fast {
        criterion = criterion
          .warm_up_time(Duration::from_millis(100))
          .measurement_time(Duration::from_millis(500))
          .sample_size(20)
          .nresamples(10_000)
          .without_plots()
          .output_directory(Path::new("target/criterion-fast"));
      }

      if let Some(filter) = filter {
        criterion = criterion.with_filter(filter);
      }

      solver.bench(&mut criterion)?;
      criterion.final_summary();

      Ok(())
    }
  }
}
