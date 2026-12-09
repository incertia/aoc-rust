#[macro_export]
macro_rules! impl_solver {
  (
    $id:ident,
    $day:literal
    $(, $p:path $(, $a:path $(, $b:path)?)?)?
    $(,)?
  ) => {
    $crate::impl_solver!(@register
      $id, $day, None
      $(, $p $(, $a $(, $b)?)?)?
    );
  };

  // No parser or solvers.
  (@register $id:ident, $day:literal, $name:expr) => {
    pub const $id: $crate::AdventSolver =
      $crate::AdventSolver::new(
        $day,
        $name,
        |_| $crate::RunReport::default(),
        |_, _, _| {},
      );
  };

  // Parser and optional solvers.
  (
    @register $id:ident, $day:literal, $name:expr,
    $p:path $(, $a:path $(, $b:path)?)?
  ) => {
    pub const $id: $crate::AdventSolver =
      $crate::AdventSolver::new(
        $day,
        $name,
        |input| {
          $crate::specialize::run(
            input,
            $p,
            $crate::impl_solver!(@part $($a)?),
            $crate::impl_solver!(@part $($($b)?)?),
          )
        },
        |input, criterion, group_name| {
          $crate::specialize::bench(
            input,
            criterion,
            group_name,
            $p,
            $crate::impl_solver!(@part $($a)?),
            $crate::impl_solver!(@part $($($b)?)?),
          )
        },
      );
  };

  (@part $solver:path) => {
    Some($solver)
  };

  (@part) => {
    None::<fn(&_) -> $crate::Solution>
  };
}

#[macro_export]
macro_rules! impl_solver_named {
  (
    $id:ident,
    $day:literal,
    $name:literal
    $(, $p:path $(, $a:path $(, $b:path)?)?)?
    $(,)?
  ) => {
    $crate::impl_solver!(@register
      $id, $day, Some($name)
      $(, $p $(, $a $(, $b)?)?)?
    );
  };
}
