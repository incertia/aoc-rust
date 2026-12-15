//! Day 3 - Foggy Forest
//!
//! The fundamental algorithm is as follows.
//!
//! 1. Store the input points as a packed grid to support `O(1)` lookup. This
//!    avoids performance penalties due to hashing.
//! 2. Store a list of point coordinates. This way we can effectively iterate
//!    through the points. Our input is at 6% density, so this should be quite
//!    good.
//! 3. Iterate through pairwise distinct points. Treat them as the main diagonal
//!    of a square and test if the square exists instead of an edge (reduces
//!    double counting by a factor of 2). We prioritize the main diagonal, where
//!    `bx - ax > 0`. This means we no longer double count squares, meaning our
//!    final count is accurate. We can check if the square was axis aligned by
//!    examining the components of the diagonal vector.
//!
//! Here is a list of perfomance improvements:
//!
//! 1. We take advantage of `memchr` and use SIMD to find occurrences of points.
//! 2. We split the points into two buckets based on the parity of x + y. If the
//!    parity of x + y disagree on the main diagonal, the other two points land
//!    in between grid points (half integers). This splits each bucket into
//!    approximately half the size of the full bucket so a sequential scan of
//!    both buckets is expected to take half the time (`2 * (1/2)^2`).
//! 3. We or cx2, cy2, dx2, dy2 together to perform 1 comparison instead of 4.
//! 4. We pack cy2/cx2 and dy2/dx2 into an i32 before finally right shifting by
//!    1, saving 2 right shifts.
//! 5. We use a hybrid check to increment total and aligned counts. Since the
//!    input graphs are not too dense, the first branch should predict false
//!    with high accuracy, and the code inside is written to be branchless.
//! 6. We parallelize the count between buckets.
//! 7. Within each bucket, we parallelize the work according to a tuning
//!    parameter `CHUNK_SIZE`.
//!
//! We considered a branchless bounds check by casting coordinates to u8, which
//! wraps out of bounds coordinates to other out of bounds coordinates, as long
//! as the input grid had side length <= 171, which would automatically fail the
//! contains checks.
//!
//! At `CHUNK_SIZE = 14`, we obtain a benchmark of 94.5us on an M4 Pro.
use core::ops::Range;

use rayon::prelude::*;

use aoc::{Solution, impl_solver_named};

const MAX_GRID: usize = 256;
const COORD_BITS: u32 = MAX_GRID.ilog2();
const COORD_MASK: u16 = (MAX_GRID - 1) as u16;
const WORD_BITS: usize = u64::BITS as usize;
const WORDS: usize = MAX_GRID.div_ceil(WORD_BITS);

const _: () = assert!(MAX_GRID.is_power_of_two());
const _: () = assert!(2 * COORD_BITS <= u16::BITS);

// #[inline]
// fn pack_wrapping(x2: i32, y2: i32) -> u16 {
//   let x = (x2 >> 1) as u16 & COORD_MASK;
//   let y = (y2 >> 1) as u16 & COORD_MASK;
//   (y << COORD_BITS) | x
// }

type Point = (u8, u8);

struct Grid {
  bits: [[u64; WORDS]; MAX_GRID],
  points: [Vec<Point>; 2],
}

impl Grid {
  #[inline]
  fn contains(&self, p: u16) -> bool {
    let x = (p & COORD_MASK) as usize;
    let y = (p >> COORD_BITS) as usize;
    self.bits[y][x / WORD_BITS] & (1 << (x % WORD_BITS)) != 0
  }

  #[inline]
  fn count_range(&self, points: &[Point], range: Range<usize>) -> (u16, u16) {
    let mut aligned = 0;
    let mut total = 0;
    let start = range.start;

    for (i, &(ax, ay)) in points[range].iter().enumerate() {
      let i = start + i;
      let ax = ax as i32;
      let ay = ay as i32;

      for &(bx, by) in &points[i + 1..] {
        let bx = bx as i32;
        let vx = bx - ax;

        // early reject non-canonical diagonals, so we only count squares once
        // this avoids decoding by, coordinate/distance computation, bounds
        // checks, and raster checks
        if vx <= 0 {
          continue;
        }

        let by = by as i32;
        let vy = by - ay;

        let sx = ax + bx;
        let sy = ay + by;

        // compute the coordinates of c and d along the other diagonal
        // delay the division by 2, since we can perform the required
        // divisions in 2 bit shifts, rather than 4
        let cx2 = sx - vy;
        let cy2 = sy + vx;
        let dx2 = sx + vy;
        let dy2 = sy - vx;

        // since MAX_GRID is a power of 2, OR-ing coordinates together will
        // not accidentally trigger out of bounds
        if (cx2 | cy2 | dx2 | dy2) as usize >= 2 * MAX_GRID {
          continue;
        }

        let c = (((cy2 << COORD_BITS) | cx2) >> 1) as u16;
        let d = (((dy2 << COORD_BITS) | dx2) >> 1) as u16;
        // let (c, d) = (pack_wrapping(cx2, cy2), pack_wrapping(dx2, dy2));

        if self.contains(c) {
          let found = self.contains(d) as u16;
          total += found;
          aligned += found & (vx == vy) as u16;
        }
      }
    }

    (aligned, total)
  }

  #[inline]
  fn count_partition<const CHUNK_SIZE: usize>(
    &self,
    points: &[Point],
  ) -> (u16, u16) {
    points
      .par_chunks(CHUNK_SIZE)
      .enumerate()
      .map(|(i, chunk)| {
        let start = i * CHUNK_SIZE;
        self.count_range(points, start..start + chunk.len())
      })
      .reduce(|| (0, 0), |(a0, t0), (a1, t1)| (a0 + a1, t0 + t1))
  }

  #[inline]
  fn count_squares<const CHUNK_SIZE: usize>(&self) -> (u16, u16) {
    let ((a0, t0), (a1, t1)) = rayon::join(
      || self.count_partition::<CHUNK_SIZE>(&self.points[0]),
      || self.count_partition::<CHUNK_SIZE>(&self.points[1]),
    );

    (a0 + a1, t0 + t1)
  }
}

struct Input {
  a: u16,
  b: u16,
}

fn parse(input: &[u8]) -> Input {
  let width = input.iter().position(|&b| b == b'\n').unwrap();
  let stride = width + 1;

  let mut bits = [[0; WORDS]; MAX_GRID];
  let mut points = [Vec::with_capacity(1024), Vec::with_capacity(1024)];

  for (y, row) in input.chunks_exact(stride).enumerate() {
    for x in memchr::memchr_iter(b'#', row) {
      // llvm should reliably convert these to x >> 6 and x & 63
      bits[y][x / WORD_BITS] |= 1 << (x % WORD_BITS);
      points[(x ^ y) & 1].push((x as u8, y as u8));
    }
  }

  let (a, b) = Grid { bits, points }.count_squares::<14>();
  Input { a, b }
}

fn solve_a(input: &Input) -> Solution {
  Solution::Number(input.a as i64)
}

fn solve_b(input: &Input) -> Solution {
  Solution::Number(input.b as i64)
}

impl_solver_named!(SOLVER, 3, "general", parse, solve_a, solve_b);
