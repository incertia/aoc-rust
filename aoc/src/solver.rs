use criterion::Criterion;
use regex::Regex;

use crate::{AdventRuntimeError, AdventYearSolver};

#[derive(Clone, Copy, Debug, Default, Hash)]
pub struct AdventSolver {
  pub years: &'static [AdventYearSolver],
}

impl AdventSolver {
  pub const fn new(years: &'static [AdventYearSolver]) -> Self {
    Self { years }
  }

  pub fn run(
    &self,
    year: i64,
    day: i64,
    filter: Option<&Regex>,
  ) -> Result<(), AdventRuntimeError> {
    self
      .years
      .iter()
      .find(|s| s.year == year)
      .ok_or(AdventRuntimeError::UnknownYear(year))?
      .run(day, filter)
  }

  pub fn bench(
    &self,
    criterion: &mut Criterion,
  ) -> Result<(), AdventRuntimeError> {
    for year in self.years {
      year.bench(criterion)?;
    }
    Ok(())
  }
}
