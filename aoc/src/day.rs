use criterion::Criterion;

use crate::RunReport;

type RunFn = fn(&[u8]) -> RunReport;
type BenchFn = fn(&[u8], &mut Criterion, &str);

#[derive(Clone, Copy, Debug, Hash)]
pub struct AdventDaySolver {
  day: i64,
  name: Option<&'static str>,
  run: RunFn,
  bench: BenchFn,
}

impl AdventDaySolver {
  pub const fn new(
    day: i64,
    name: Option<&'static str>,
    run: RunFn,
    bench: BenchFn,
  ) -> Self {
    Self {
      day,
      name,
      run,
      bench,
    }
  }

  pub const fn day(&self) -> i64 {
    self.day
  }

  pub const fn name(&self) -> &'static str {
    match self.name {
      None => "(unnamed)",
      Some(s) => s,
    }
  }

  pub fn run(&self, input: &[u8]) -> RunReport {
    (self.run)(input)
  }

  pub fn bench(
    &self,
    input: &[u8],
    criterion: &mut Criterion,
    bench_group: &str,
  ) {
    (self.bench)(input, criterion, bench_group)
  }
}

#[cfg(test)]
mod test {
  use super::AdventDaySolver;
  use crate::{Solution, specialize};

  type Input = Vec<u8>;
  const TEST_STRING: &[u8] =
    b"012345678901234567890123456789012345678901234567890123456789";

  fn solve_a(i: &Vec<u8>) -> Solution {
    Solution::Number(i.len() as i64)
  }
  fn solve_b(i: &Vec<u8>) -> Solution {
    Solution::Text(str::from_utf8(&i[3..10]).expect("ok").to_owned())
  }
  fn parse(i: &[u8]) -> Input {
    i.to_owned()
  }

  #[test]
  fn test_run() {
    let solver = AdventDaySolver::new(
      1,
      None,
      |input| specialize::run(input, Some(parse), Some(solve_a), Some(solve_b)),
      |input, criterion, group_name| {
        specialize::bench(
          input,
          criterion,
          group_name,
          Some(parse),
          Some(solve_a),
          Some(solve_b),
        )
      },
    );
    solver.run(TEST_STRING);
  }
}
