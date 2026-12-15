use core::time::Duration;
use std::path::Path;

use clap::{Parser, Subcommand};
use criterion::Criterion;
use regex::Regex;

use crate::{AdventRuntimeError, AdventSolver, AdventYearSolver};

#[derive(Debug, Parser)]
struct AocArgs {
  #[command(subcommand)]
  command: AocCommand,
}

#[derive(Debug, Parser)]
struct AocYearArgs {
  #[command(subcommand)]
  command: AocYearCommand,
}

#[derive(Debug, Subcommand)]
enum AocCommand {
  Run {
    year: i64,
    day: i64,
    filter: Option<String>,
  },
  Bench(BenchArgs),
}

#[derive(Debug, Subcommand)]
enum AocYearCommand {
  Run { day: i64, filter: Option<String> },

  Bench(BenchArgs),
}

#[derive(Debug, clap::Args)]
struct BenchArgs {
  filter: Option<String>,

  #[arg(long)]
  fast: bool,
}

impl BenchArgs {
  fn criterion(self) -> Criterion {
    let mut criterion = Criterion::default();

    if self.fast {
      criterion = criterion
        .warm_up_time(Duration::from_millis(100))
        .measurement_time(Duration::from_millis(500))
        .sample_size(20)
        .nresamples(10_000)
        .without_plots()
        .output_directory(Path::new("target/criterion-fast"));
    }

    if let Some(filter) = self.filter {
      criterion = criterion.with_filter(filter);
    }

    criterion
  }
}

pub fn aoc_main(solver: &AdventSolver) -> Result<(), AdventRuntimeError> {
  match AocArgs::parse().command {
    AocCommand::Run { year, day, filter } => {
      let filter = filter.as_deref().map(Regex::new).transpose()?;
      solver.run(year, day, filter.as_ref())
    }
    AocCommand::Bench(args) => {
      let mut criterion = args.criterion();
      solver.bench(&mut criterion)?;
      criterion.final_summary();
      Ok(())
    }
  }
}

pub fn aoc_year_main(
  solver: &AdventYearSolver,
) -> Result<(), AdventRuntimeError> {
  match AocYearArgs::parse().command {
    AocYearCommand::Run { day, filter } => {
      let filter = filter.as_deref().map(Regex::new).transpose()?;
      solver.run(day, filter.as_ref())
    }
    AocYearCommand::Bench(bench) => {
      let mut criterion = bench.criterion();
      solver.bench(&mut criterion)?;
      criterion.final_summary();

      Ok(())
    }
  }
}
