mod error;
pub mod macros;
mod report;
mod solver;
pub mod specialize;
mod year;

use core::time::Duration;
use std::path::Path;

use clap::Parser;
use criterion::Criterion;

pub use report::{RunReport, Timed};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Solution {
  Number(i64),
  Text(String),
}

impl std::fmt::Display for Solution {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Solution::Number(i) => write!(f, "{}", i),
      Solution::Text(s) => write!(f, "{}", s),
    }
  }
}

pub use error::AdventRuntimeError;
pub use solver::AdventSolver;
pub use year::AdventYearSolver;

#[derive(Parser)]
struct AocArgs {
  day: Option<i64>,

  #[arg(short, long)]
  bench: bool,
  #[arg(short, long)]
  fast: bool,
  //#[arg(short, long)]
  //samples: Option<u32>,
}

pub fn aoc_main(solver: &AdventYearSolver) -> Result<(), AdventRuntimeError> {
  let args = AocArgs::parse();
  let day = args.day.unwrap_or(1);
  if args.bench {
    let mut criterion = Criterion::default().without_plots();

    if args.fast {
      criterion = criterion
        .warm_up_time(Duration::from_millis(250))
        .measurement_time(Duration::from_millis(1000))
        .sample_size(100)
        .nresamples(10_000)
        .output_directory(Path::new("target/fast/criterion"));
    }

    solver.bench(day, &mut criterion)?;
    criterion.final_summary();

    Ok(())
  } else {
    solver.run(day)
  }
}
