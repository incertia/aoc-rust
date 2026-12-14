use aoc::AdventYearSolver;

mod day01;

pub const SOLVER: AdventYearSolver =
  AdventYearSolver::new(2026, &[day01::SOLVER_HIST, day01::SOLVER_CHEATING]);
