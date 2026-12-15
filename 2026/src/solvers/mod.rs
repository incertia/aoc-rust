use aoc::AdventYearSolver;

mod day01;
mod day02;
mod day03;

pub const SOLVER: AdventYearSolver = AdventYearSolver::new(
  2026,
  &[
    day01::SOLVER_HIST,
    day01::SOLVER_CHEATING,
    day02::SOLVER_MIN,
    // day02::SOLVER_OR,
    day03::SOLVER,
  ],
);
