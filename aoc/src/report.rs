use crate::Solution;

use core::time::Duration;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct Timed<T> {
  pub(crate) val: T,
  pub(crate) duration: Duration,
}

impl<T> Timed<T> {
  pub fn new(f: impl FnOnce() -> T) -> Self {
    let now = Instant::now();
    let val = core::hint::black_box(f());
    let duration = now.elapsed();
    Self { val, duration }
  }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Hash)]
pub struct RunReport {
  pub(crate) parse: Option<Duration>,
  pub(crate) solve_a: Option<Timed<Solution>>,
  pub(crate) solve_b: Option<Timed<Solution>>,
}

impl core::fmt::Display for RunReport {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    writeln!(f, "  Parse: {:?}", self.parse)?;

    if let Some(a) = &self.solve_a {
      writeln!(f, "  Part A: {} ({:?})", a.val, a.duration)?;
    }

    if let Some(b) = &self.solve_b {
      writeln!(f, "  Part B: {} ({:?})", b.val, b.duration)?;
    }

    Ok(())
  }
}
