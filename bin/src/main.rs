use aoc::{AdventSolver, aoc_main};

const SOLVER: AdventSolver =
  AdventSolver::new(&[aoc_2016::SOLVER, aoc_2026::SOLVER]);

fn main() -> Result<(), aoc::AdventRuntimeError> {
  aoc_main(&SOLVER)
}
