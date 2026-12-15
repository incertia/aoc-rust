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
//! To optimize, we provide 2 implementations.
//!
//! The first utilizes SWAR. Instead of encoding `roygbv` to `612345`, we
//! instead encode each character to a 5-bit string as follows.
//!
//! ```text
//! o -> 00000
//! y -> 00001
//! g -> 00011
//! b -> 00111
//! v -> 01111
//! r -> 11111
//! ```
//!
//! This keeps the desired ordering, and the desired index is just the
//! population count + 1.
//!
//! This can be performed efficiently with the `encode8` function, which
//! exploits the almost perfect hash `(c >> 2) & 7`, from the baseline
//! `parse_min` implementation. We extract the 3 bit planes `x`, `y`, and `z`,
//! while deriving boolean expressions for when we should set the output bits.
//! We turn `wraps` into 8 lanes of `u8` wrap counting. Testing each transition
//! simply means loading the previous state, which can be obtained by inserting
//! `prev` into a shifted `cur`.
//!
//! To count transitions, we simply set the high bit of `prev` and subtract
//! `cur`. This prevents borrowing across each lane, and we can check if
//! wrapping happened by testing the high bit. For example, the transition
//! `r -> r` is represented by `1001_1111 - 0001_1111 = 1000_0000`, so a wrap
//! happened. In the case `y -> v`, we have `1000_0001 - 0000_1111 = 0111_0010`,
//! so a wrap did not happen.
//!
//! A minimum operation is simply a bitwise AND.
//!
//! After parsing as many 8 byte chunks as possible, we defer to `parse_min` to
//! finish the implementation.
//!
//! On Apple silicon Macs, we can do even better. We can use AArch64 NEON to
//! process 128 bits at a time, which processes 16 characters at once. NEON also
//! has a per-lane minimum instruction, so we do not need to use such a complex
//! encoding scheme, as we can just look up the desired index with a SIMD
//! lookup. Refer to the implementation of `parse_neon` for more specifics.
//!
//! Our runtime on a M4 Pro is 100ns for SWAR and 23ns for NEON. The limit is
//! 2047 characters for SWAR and 4095 for NEON, before we run into lane overflow
//! issues.
use aoc::{Solution, impl_solver_named};

struct Input {
  a: i64,
  b: i64,
}

// this performed worse than parse_swar
// fn parse_min(input: &[u8]) -> Input {
//   let input = input.strip_suffix(b"\n").unwrap_or(input);
//   let mut wraps = 0u16;
//   let mut prev = 6u8;
//   let mut min = 6u8;
//
//   for &c in input {
//     let cur = ((0x0256_1034u32 >> (c & 0x1c)) & 0xf) as u8;
//     wraps += u16::from(cur <= prev);
//     min = min.min(cur);
//     prev = cur;
//   }
//
//   Input {
//     a: 6 * wraps as i64 + prev as i64 - 6,
//     b: 6 * input.len() as i64 + min as i64 - 6,
//   }
// }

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

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;

#[inline]
fn encode8(w: u64) -> u64 {
  let x = (w >> 2) & ONES;
  let y = (w >> 3) & ONES;
  let z = (w >> 4) & ONES;

  let t0 = ONES ^ (x & y);
  let t1 = ONES ^ y;
  let t2 = t1 & (z | !x);
  let t3 = t1 & z;
  let t4 = t3 & !x;

  t0 | (t1 << 1) | (t2 << 2) | (t3 << 3) | (t4 << 4)
}

fn parse_swar(input: &[u8]) -> Input {
  let input = input.strip_suffix(b"\n").unwrap_or(input);

  let (blocks, tail) = input.as_chunks::<8>();

  let mut wraps = 0u64;
  let mut mins = 31 * ONES;
  let mut prev = 31u8;

  for &block in blocks {
    let cur = encode8(u64::from_le_bytes(block));
    let prevs = (cur << 8) | u64::from(prev);

    wraps += (((prevs | HIGH) - cur) & HIGH) >> 7;
    mins &= cur;
    prev = (cur >> 56) as u8;
  }

  // reduce the wrap counters
  let mut wraps = wraps.to_le_bytes().into_iter().map(u16::from).sum::<u16>();

  // reduce the minimum and decode the indices
  let mut min = mins
    .to_le_bytes()
    .into_iter()
    .fold(31u8, |a, b| a & b)
    .count_ones() as u8
    + 1;

  let mut prev = prev.count_ones() as u8 + 1;

  for &c in tail {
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

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
fn parse_neon_unsafe(input: &[u8]) -> Input {
  use std::arch::aarch64::*;

  // each color character has a unique "absolute difference" with 'm', so we can
  // derive a 16-entry lookup table
  //
  // the entries are keyed on |c - 'm'|, which is automatically < 16 (there are
  // only 26 characters)
  const LUT: [u8; 16] = [0, 0, 1, 0, 0, 6, 3, 0, 0, 5, 0, 4, 2, 0, 0, 0];

  let input = input.strip_suffix(b"\n").unwrap_or(input);
  let (blocks, tail) = input.as_chunks::<16>();

  // first, load lut into a neon register
  // SAFETY: lut is 16 bytes
  let lut = unsafe { vld1q_u8(LUT.as_ptr()) };

  // load another register with 16 copies of 'm', so we can perform the
  // absolute difference
  let center = vdupq_n_u8(b'm');

  // load wraps with 16 copies of 0
  let mut wraps = vdupq_n_u8(0);

  // load mins with 16 copies of 6
  let mut mins = vdupq_n_u8(6);

  // load prev with 16 copies of 6
  // only the 16th copy of prev matters for the first iteration
  let mut prev = vdupq_n_u8(6);

  for block in blocks {
    // load the next 16 bytes directly into a register
    // SAFETY: each block is 16 bytes
    let raw = unsafe { vld1q_u8(block.as_ptr()) };

    // lookup cur via lut, after calculating the absolute difference
    let cur = vqtbl1q_u8(lut, vabdq_u8(raw, center));

    // read prev || cur as 32-bytes, and read a 16 byte register starting from
    // byte 15
    let prevs = vextq_u8::<15>(prev, cur);

    // leq produces all 1 bytes on leq, so we get 255. therefore to add 1 when
    // leq, we subtract the result
    wraps = vsubq_u8(wraps, vcleq_u8(cur, prevs));

    // performs 16 min operations at once
    mins = vminq_u8(mins, cur);

    prev = cur;
  }

  // add all 16 of the 8 bit lanes together, which widens to u16 otherwise there
  // are overflow issues
  let mut wraps = vaddlvq_u8(wraps);

  // compute the min of all 16 lanes
  let mut min = vminvq_u8(mins);

  // get the 15th byte of prev for the final parse_min pass
  let mut prev = vgetq_lane_u8::<15>(prev);

  for &c in tail {
    let cur = ((0x0256_1034u32 >> (c & 0x1c)) & 7) as u8;
    wraps += u16::from(cur <= prev);
    min = min.min(cur);
    prev = cur;
  }

  Input {
    a: 6 * i64::from(wraps) + i64::from(prev) - 6,
    b: 6 * input.len() as i64 + i64::from(min) - 6,
  }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[inline]
fn parse_neon(input: &[u8]) -> Input {
  // SAFETY: neon is guaranteed by the compilation target
  unsafe { parse_neon_unsafe(input) }
}

fn solve_a(input: &Input) -> Solution {
  Solution::Number(input.a)
}

fn solve_b(input: &Input) -> Solution {
  Solution::Number(input.b)
}

// impl_solver_named!(SOLVER_MIN, 2, "min", parse_min, solve_a, solve_b);
// impl_solver_named!(SOLVER_OR, 2, "or", parse_or, solve_a, solve_b);
impl_solver_named!(SOLVER_SWAR, 2, "swar", parse_swar, solve_a, solve_b);
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
impl_solver_named!(SOLVER_NEON, 2, "neon", parse_neon, solve_a, solve_b);
