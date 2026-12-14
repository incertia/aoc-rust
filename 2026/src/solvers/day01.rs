//! Day 1 - Dusty Shed
//!
//! Our main approach for this day is going to be utilizing the idea that the
//! input does not contain numbers of arbitrary size. In particular, our input
//! is shaped to always be 3 digits, but we will treat the first line as an
//! indication of how large we should allocate our histogram.
//!
//! We implement a two-phase solver. One tight loop to update the histogram and
//! another tight loop to read its entries, retaining only the minimum and
//! maximum entries. The problem should guarantee three unique mins and maxes,
//! so we do not need to do any tiebreaker logic. Two loops keeps the counting
//! loop free of selection related branches and dependencies.
//!
//! Memory safety of this program is guaranteed only by input invariants. i.e.
//! the input file must contain lines consisting of numbers with the same amount
//! of digits, with a maximum of 4, since 65535 is less than 99999.
//!
//! maneatingape/advent-of-code-rust reports 8us for day 1 on an M2 MAX, we
//! achieve 1.82us on an M4 Pro. They also cheat by constructing the histogram
//! and sorting it in the parse phase so that the solvers do O(1) work. If we
//! follow the same cheating approach, then we achieve 1.70us benchmark.
use aoc::{Solution, impl_solver_named};

struct Input {
  nums: Vec<u16>,
  len: usize,
}

unsafe fn parse_fixed<const N: usize>(input: &[u8]) -> u16 {
  let mut acc = 0;
  for i in 0..N {
    acc = acc * 10 + (unsafe { input.get_unchecked(i) } - b'0') as u16;
  }
  acc
}

// by parsing the input as fixed size chunks, we can avoid performance losses
// from comparing bytes to '\n' and branching.
fn parse_records<const N: usize, const STRIDE: usize>(
  input: &[u8],
) -> Vec<u16> {
  assert_eq!(STRIDE, N + 1);

  let (chunks, tail) = input.as_chunks::<STRIDE>();
  let mut nums = Vec::with_capacity(input.len().div_ceil(STRIDE));

  nums.extend(chunks.iter().map(|s| unsafe { parse_fixed::<N>(s) }));

  // handle an input without a trailing newline
  if !tail.is_empty() {
    assert_eq!(tail.len(), N);
    nums.push(unsafe { parse_fixed::<N>(tail) });
  }

  nums
}

fn parse(input: &[u8]) -> Input {
  let len = input
    .iter()
    .position(|&c| c == b'\n')
    .unwrap_or(input.len());

  // call the compiler optimized implementations of parse_fixed
  let nums = match len {
    0 => Vec::new(),
    1 => parse_records::<1, 2>(input),
    2 => parse_records::<2, 3>(input),
    3 => parse_records::<3, 4>(input),
    4 => parse_records::<4, 5>(input),
    n => panic!("unsupported number length: {n}"),
  };

  Input { nums, len }
}

#[inline]
// use a packed u32 representation so that the ordering becomes super simple
// this way comparison orders primarily by occurrence count and then value
fn pack(value: u16, count: u16) -> u32 {
  ((count as u32) << 16) | value as u32
}

#[inline]
// use a function to *strongly* hint at conditional selection so the compiler
// can generate branchless instructions
fn order(a: u32, b: u32) -> (u32, u32) {
  (a.max(b), a.min(b))
}

fn solve_a(input: &Input) -> Solution {
  let hist_len = 10usize.pow(input.len as u32);
  let mut hist = vec![0u16; hist_len];

  for &x in &input.nums {
    let count = unsafe { hist.get_unchecked_mut(x as usize) };
    *count += 1;
  }

  // top is a decreasing array of packed (num, occurrences)
  let mut top = [0u32; 3];
  for (x, count) in hist.into_iter().enumerate() {
    if count as u32 <= top[2] >> 16 {
      continue;
    }

    let p = pack(x as u16, count);
    (top[1], top[2]) = order(top[1], p);
    (top[0], top[1]) = order(top[0], top[1]);
  }

  let a = top[0] as u16;
  let b = top[1] as u16;
  let c = top[2] as u16;
  Solution::Number((a as u64 * b as u64 * c as u64) as i64)
}

fn solve_b(input: &Input) -> Solution {
  let hist_len = 10usize.pow(input.len as u32);
  let mut hist = vec![0u16; hist_len];

  for &x in &input.nums {
    let count = unsafe { hist.get_unchecked_mut(x as usize) };
    *count += 1;
  }

  // bottom is an increasing array of (num, occurrences) by occurrences
  let mut bot = [u32::MAX; 3];
  for (x, count) in hist.into_iter().enumerate() {
    if count == 0 || count as u32 >= bot[2] >> 16 {
      continue;
    }

    let p = pack(x as u16, count);
    (bot[2], bot[1]) = order(bot[1], p);
    (bot[1], bot[0]) = order(bot[0], bot[1]);
  }

  let a = bot[0] as u16;
  let b = bot[1] as u16;
  let c = bot[2] as u16;
  Solution::Number((a as u64 * b as u64 * c as u64) as i64)
}

impl_solver_named!(SOLVER_HIST, 1, "hist", parse, solve_a, solve_b);

struct InputHist {
  a: i64,
  b: i64,
}

// a cheating parser that avoids allocating a vec containing the input lines
fn build_hist<const N: usize, const STRIDE: usize>(input: &[u8]) -> Vec<u16> {
  assert_eq!(STRIDE, N + 1);

  let mut hist = vec![0u16; 10usize.pow(N as u32)];
  let (chunks, tail) = input.as_chunks::<STRIDE>();

  for s in chunks {
    let x = unsafe { parse_fixed::<N>(s) };
    let count = unsafe { hist.get_unchecked_mut(x as usize) };
    *count += 1;
  }

  if !tail.is_empty() {
    assert_eq!(tail.len(), N);
    let x = unsafe { parse_fixed::<N>(tail) };
    let count = unsafe { hist.get_unchecked_mut(x as usize) };
    *count += 1;
  }

  hist
}

// a cheating parser that precomputes all the work so that its solvers are O(1)
fn parse_hist(input: &[u8]) -> InputHist {
  let len = input
    .iter()
    .position(|&c| c == b'\n')
    .unwrap_or(input.len());

  let hist = match len {
    1 => build_hist::<1, 2>(input),
    2 => build_hist::<2, 3>(input),
    3 => build_hist::<3, 4>(input),
    4 => build_hist::<4, 5>(input),
    n => panic!("unsupported number length: {n}"),
  };

  let mut top = [0u32; 3];
  let mut bot = [u32::MAX; 3];

  for (x, count) in hist.into_iter().enumerate() {
    if count == 0 {
      continue;
    }

    let count = count as u32;

    if count > top[2] >> 16 {
      let p = pack(x as u16, count as u16);
      (top[1], top[2]) = order(top[1], p);
      (top[0], top[1]) = order(top[0], top[1]);
    }

    if count < bot[2] >> 16 {
      let p = pack(x as u16, count as u16);
      (bot[2], bot[1]) = order(bot[1], p);
      (bot[1], bot[0]) = order(bot[0], bot[1]);
    }
  }

  let top0 = top[0] as u16;
  let top1 = top[1] as u16;
  let top2 = top[2] as u16;
  let a = (top0 as u64 * top1 as u64 * top2 as u64) as i64;
  let bot0 = bot[0] as u16;
  let bot1 = bot[1] as u16;
  let bot2 = bot[2] as u16;
  let b = (bot0 as u64 * bot1 as u64 * bot2 as u64) as i64;
  InputHist { a, b }
}

fn solve_a_hist(input: &InputHist) -> Solution {
  Solution::Number(input.a)
}

fn solve_b_hist(input: &InputHist) -> Solution {
  Solution::Number(input.b)
}

impl_solver_named!(
  SOLVER_CHEATING,
  1,
  "hist-cheating",
  parse_hist,
  solve_a_hist,
  solve_b_hist
);
