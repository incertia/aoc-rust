mod day;
mod entry;
mod error;
pub mod macros;
mod report;
mod solver;
pub mod specialize;
mod year;

pub use entry::{aoc_main, aoc_year_main};
pub use error::AdventRuntimeError;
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

pub use day::AdventDaySolver;
pub use solver::AdventSolver;
pub use year::AdventYearSolver;
