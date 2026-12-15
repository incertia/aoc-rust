mod solvers;

use aoc::aoc_year_main;

fn main() -> Result<(), aoc::AdventRuntimeError> {
  aoc_year_main(&solvers::SOLVER)
}
