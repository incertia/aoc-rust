//! Day 2 - Fulminating Farmland
//!
//! Define a lookup table LUT : roygbv -> 012345. On each step, we move
//! `LUT[cur] - LUT[prev]` steps if `LUT[cur] > LUT[prev]`, and `LUT[cur] -
//! LUT[prev] + 6` steps otherwise (since we wrap). Therefore, each step adds
//! `LUT[cur] - LUT[prev] + 6 * (cur <= prev)` to our running total. Notice how
//! this is a telescoping sum, though, as it becomes `LUT[c[1]] - LUT[c[0]] +
//! LUT[c[2]] - LUT[c[1]] + ... + 6 * (...)`, so all that matters is the
//! `LUT[c[len - 1]]` and the initial lookup, which is `0`. However, we will
//! change the lookup for `r` to `6`, as it makes part B much simpler.
//!
//! In particular, to achieve the maximum, we want to sort the input in
//! descending order, starting with a chain of `r`s (if available), which is why
//! we set it to `6`. The last term of the equivalent telescoping sum is the
//! minimum value in the string.
//!
//! Overall, we just count the number of "wraps" and then calculate `6 * wraps +
//! final - initial`, setting `initial = 6` globally and `wraps = input.len()`
//! in part B.
//!
//! We use a [`u16`] to count the number of wraps to improve compiler
//! vectorization. Final statistics on my M4 Pro is 108ns.
use aoc::{Solution, impl_solver_named};

struct Input {
  a: i64,
  b: i64,
}

fn parse_min(input: &[u8]) -> Input {
  let input = input.strip_suffix(b"\n").unwrap_or(input);
  let mut wraps = 0u16;
  let mut prev = 6u8;
  let mut min = 6u8;

  for &c in input {
    let cur = ((0x0256_1034u32 >> (c & 0x1c)) & 0xf) as u8;
    wraps += u16::from(cur <= prev);
    min = min.min(cur);
    prev = cur;
  }

  Input {
    a: 6 * wraps as i64 + prev as i64 - 6,
    b: 6 * input.len() as i64 + min as i64 - 6,
  }
}

// this performed measurably worse than parse_min
// fn parse_or(input: &[u8]) -> Input {
//   let input = input.strip_suffix(b"\n").unwrap_or(input);
//   let mut wraps = 0i64;
//   let mut prev = 32u8;
//   let mut seen = 32u8;
//
//   for &c in input {
//     let cur = (0x0002_1020_0100_0408u64 >> ((c & 0x1c) << 1)) as u8;
//     wraps += i64::from(cur <= prev);
//     seen |= cur;
//     prev = cur;
//   }
//
//   Input {
//     a: 6 * wraps + prev.trailing_zeros() as i64 - 5,
//     b: 6 * input.len() as i64 + seen.trailing_zeros() as i64 - 5,
//   }
// }

fn solve_a(input: &Input) -> Solution {
  Solution::Number(input.a)
}

fn solve_b(input: &Input) -> Solution {
  Solution::Number(input.b)
}

impl_solver_named!(SOLVER_MIN, 2, "min", parse_min, solve_a, solve_b);
// impl_solver_named!(SOLVER_OR, 2, "or", parse_or, solve_a, solve_b);
