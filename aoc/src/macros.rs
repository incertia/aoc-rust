#[macro_export]
macro_rules! impl_solver {
  (
    $id:ident, $day:literal
    $(, $p:path $(, $a:path $(, $b:path)?)?)?
    $(,)?
  ) => {
    $crate::impl_solver!(@register
      $id, $day, None
      $(, $p $(, $a $(, $b)?)?)?
    );
  };

  (
    @register $id:ident, $day:literal, $name:expr
    $(, $p:path $(, $a:path $(, $b:path)?)?)?
  ) => {
    pub const $id: $crate::AdventDaySolver =
      $crate::AdventDaySolver::new(
        $day,
        $name,
        |input| {
          $crate::specialize::run(
            input,
            $crate::impl_solver!(@parse $($p)?),
            $crate::impl_solver!(@part $($($a)?)?),
            $crate::impl_solver!(@part $($($($b)?)?)?),
          )
        },
        |input, criterion, group_name| {
          $crate::specialize::bench(
            input,
            criterion,
            group_name,
            $crate::impl_solver!(@parse $($p)?),
            $crate::impl_solver!(@part $($($a)?)?),
            $crate::impl_solver!(@part $($($($b)?)?)?),
          )
        },
      );
  };

  (@parse $p:path) => {
    Some($p)
  };

  (@parse) => {
    None::<fn(&[u8]) -> ()>
  };

  (@part $s:path) => {
    Some($s)
  };

  (@part) => {
    None::<fn(&_) -> $crate::Solution>
  };
}

#[macro_export]
macro_rules! impl_solver_named {
  (
    $id:ident, $day:literal, $name:literal
    $(, $p:path $(, $a:path $(, $b:path)?)?)?
    $(,)?
  ) => {
    $crate::impl_solver!(@register
      $id, $day, Some($name)
      $(, $p $(, $a $(, $b)?)?)?
    );
  };
}
