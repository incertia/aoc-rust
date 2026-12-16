use aoc::AdventYearSolver;

mod day01;
mod day02;
mod day03;
mod day04;

pub const SOLVER: AdventYearSolver = AdventYearSolver::new(
  2026,
  &[
    day01::SOLVER_HIST,
    day01::SOLVER_CHEATING,
    // day02::SOLVER_MIN,
    // day02::SOLVER_OR,
    day02::SOLVER_SWAR,
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    day02::SOLVER_NEON,
    day03::SOLVER,
    day04::SOLVER_SWAR,
    // #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // day04::SOLVER_NEON2,
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    day04::SOLVER_NEON4,
  ],
);
