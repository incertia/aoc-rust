use crate::{RunReport, Solution, Timed};

use criterion::{BenchmarkGroup, Criterion, measurement::Measurement};

use core::hint::black_box;

// generic run function
pub fn run<'a, I, P, A, B>(
  input: &'a [u8],
  parse: Option<P>,
  solve_a: Option<A>,
  solve_b: Option<B>,
) -> RunReport
where
  P: FnOnce(&'a [u8]) -> I,
  A: FnOnce(&I) -> Solution,
  B: FnOnce(&I) -> Solution,
{
  if let Some(parse) = parse {
    let Timed {
      val: input,
      duration: parse,
    } = Timed::new(|| parse(input));
    let solve_a = solve_a.map(|f| Timed::new(|| f(&input)));
    let solve_b = solve_b.map(|f| Timed::new(|| f(&input)));
    RunReport {
      parse: Some(parse),
      solve_a,
      solve_b,
    }
  } else {
    RunReport::default()
  }
}

// generic fn that creates the benchmarks we are looking for
pub fn bench<'a, I, P, A, B>(
  input: &'a [u8],
  criterion: &mut Criterion,
  group_name: &str,
  parse: Option<P>,
  solve_a: Option<A>,
  solve_b: Option<B>,
) where
  P: Fn(&'a [u8]) -> I,
  A: Fn(&I) -> Solution,
  B: Fn(&I) -> Solution,
{
  let mut group = criterion.benchmark_group(group_name);

  if let Some(parse) = parse {
    group.bench_function("parse", |b| {
      b.iter_with_large_drop(|| parse(black_box(input)));
    });

    if let Some(solve) = &solve_a {
      bench_part(&mut group, input, &parse, solve, "solve_a", "parse_solve_a");
    }

    if let Some(solve) = &solve_b {
      bench_part(&mut group, input, &parse, solve, "solve_b", "parse_solve_b");
    }

    if let (Some(solve_a), Some(solve_b)) = (&solve_a, &solve_b) {
      group.bench_function("full", |b| {
        b.iter_with_large_drop(|| {
          let input = parse(black_box(input));
          let a = solve_a(black_box(&input));
          let b = solve_b(black_box(&input));
          (input, a, b)
        });
      });
    }
  }

  group.finish();
}

// helper function to bench both solve and parse+solve
fn bench_part<'a, I, P, A, B>(
  group: &mut BenchmarkGroup<'_, B>,
  input: &'a [u8],
  parse: P,
  solve: A,
  solve_name: &str,
  combined_name: &str,
) where
  P: Fn(&'a [u8]) -> I,
  A: Fn(&I) -> Solution,
  B: Measurement,
{
  group.bench_function(solve_name, |b| {
    let input = parse(input);
    b.iter_with_large_drop(|| solve(black_box(&input)));
  });

  group.bench_function(combined_name, |b| {
    b.iter_with_large_drop(|| {
      let input = parse(black_box(input));
      let solution = solve(&input);
      (input, solution)
    });
  });
}
