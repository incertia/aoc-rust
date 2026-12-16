//! Day 4 - Perilous Pier
//!
//! This day was a very good day for SWAR. We are able to get a perfect hash off
//! of 3 bits and extract the length of the input very efficiently. I would
//! check the file comments for the exact implementation details of
//! `parse_swar`.
//!
//! To further optimize, we try to process 4 lines at a time using NEON. This
//! results in the primary 4-line phase, a secondary 2-line phase, and then the
//! final single line phase reduces to `parse_swar`.
//!
//! `parse_swar` comes in at 22.1us and `parse_neon4` comes in at 12.3us.
use aoc::{Solution, impl_solver_named};

// tracks the divisors of each small test
// if a pattern with length n does not work, then it does not work for all its
// divisors
const DIVISORS: [u8; 8] = [
  0b00000000, // 0
  0b00000001, // 1
  0b00000011, // 2
  0b00000101, // 3
  0b00001011, // 4
  0b00010001, // 5
  0b00100111, // 6
  0b01000001, // 7
];

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
const SHIFTS: [i8; 8] = [0, -1, -2, -3, -4, -5, -6, -7];

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
// maps a 7-bit conflict distance mask to the shortest valid period
//
// if bit d - 1 is set, there exists a pair of incompatible known characters
// separated by distance d
//
// any divisor p of d is therefore an invalid period, since characters
// separated by a multiple of p must agree
//
// for each possible conflict mask, we accumulate the invalid periods
// using DIVISORS and extract the smallest period that is not invalid
const PERIOD_LUT: [u8; 128] = {
  let mut lut = [0; 128];
  let mut c = 0;

  while c < 128 {
    let mut invalid = 0u8;
    let mut d = 1;

    while d < 8 {
      if c & (1 << (d - 1)) != 0 {
        invalid |= DIVISORS[d];
      }
      d += 1;
    }

    lut[c] = (!invalid).trailing_zeros() as u8 + 1;
    c += 1;
  }

  lut
};

#[inline]
// find the first occurrence of '\n' or return 8 otherwise
// very convenient that if no newline is found, trailing_zeros returns 64
fn line_len(word: u64) -> usize {
  // the characters roygbv have bit 5 set, so we can test it to see if it's a
  // newline
  ((!word & 0x2020_2020_2020_2020).trailing_zeros() >> 3) as usize
}

#[inline]
// loads 2 lines into a u64 word representation
//
// SAFETY: ptr points to >= 18 readable bytes
unsafe fn load_2words(ptr: *const u8) -> (u64, u64, usize, usize) {
  // SAFETY: >= 18 readable bytes
  let w0 = u64::from_le(unsafe { ptr.cast::<u64>().read_unaligned() });
  let n0 = line_len(w0);
  // SAFETY: n0 <= 8, so at least 9 readable bytes remain
  let w1 =
    u64::from_le(unsafe { ptr.add(n0 + 1).cast::<u64>().read_unaligned() });
  let n1 = line_len(w1);
  (w0, w1, n0, n1)
}

#[inline]
// interpret x as an 8x8 bit matrix, where the bit at row r and column c
// occupies position 8*r + c
//
// the bit address therefore consists of six bits:
//
//   r2 r1 r0 | c2 c1 c0
//
// transposing the matrix amounts to exchanging the row and column components of
// every bit address
//
// we accomplish this with three independent logical address bit swaps:
//
//   before   r2 r1 r0 | c2 c1 c0
//   step 1   r2 r1 c0 | c2 c1 r0   (swaps 0)
//   step 2   r2 c1 c0 | c2 r1 r0   (swaps 1)
//   step 3   c2 c1 c0 | r2 r1 r0   (swaps 2)
//
// to exchange row and column bits of weights s = 1, 2, 4, we will perform an
// operation called a delta swap, which has the form:
//
//   t = (x ^ (x >> d)) & mask
//   x ^= t ^ (t << d)
//
// the first xor identifies differing pairs of bits at distance d, and the mask
// selects the pairs to exchange (by selecting one half)
//
// the final xors toggle both bits of every differing selected pair, effectively
// swapping them
//
// geometrically, each step exchanges the upper-right and lower-left quadrants
// of progressively larger square submatrices:
//
//   +---+---+      +---+---+
//   | A | B |      | A | C |
//   +---+---+  ->  +---+---+
//   | C | D |      | B | D |
//   +---+---+      +---+---+
//
// the mask selects all bits in the upper-right quadrant (B) of each submatrix
//
// for quadrants of side length s, these are the positions satisfying
//
//   (r & s) == 0 && (c & s) != 0
//
// the corresponding bit in the lower-left quadrant (C) is at (r+s, c-s), so its
// bit address has distance 8*s - s = 7*s, yielding d = 7, 14, 28
//
// consequently, x >> d aligns quadrant C with quadrant B, allowing us to
// compare bits via xor
//
//   s = 1       s = 2       s = 4
//
//   .#.#.#.#    ..##..##    ....####
//   ........    ..##..##    ....####
//   .#.#.#.#    ........    ....####
//   ........    ........    ....####
//   .#.#.#.#    ..##..##    ........
//   ........    ..##..##    ........
//   .#.#.#.#    ........    ........
//   ........    ........    ........
//
// since column 0 corresponds to the lsb of each byte, the selected rows are
// encoded as 0xaa, 0xcc, and 0xf0, respectively
//
// packing these rows into a u64 gives the masks:
//
//   0x00aa_00aa_00aa_00aa
//   0x0000_cccc_0000_cccc
//   0x0000_0000_f0f0_f0f0
fn transpose(mut x: u64) -> u64 {
  let t = (x ^ (x >> 7)) & 0x00aa_00aa_00aa_00aa;
  x ^= t ^ (t << 7);

  let t = (x ^ (x >> 14)) & 0x0000_cccc_0000_cccc;
  x ^= t ^ (t << 14);

  let t = (x ^ (x >> 28)) & 0x0000_0000_f0f0_f0f0;
  x ^= t ^ (t << 28);

  x
}

#[inline]
// parses a u64 word representing 8 input bytes into a u32 containing
//
// 1. 3 bit-planes of length 8 to identify each of the (up to) 8 characters
// 2. an 8 bit known mask so we know which characters we need to check
fn parse_word(word: u64, n: usize) -> u32 {
  // by transposing the input word consisting of 8 input bytes, we instead
  // obtain 8 bit planes of 8 bits each
  let x = transpose(word);

  // put plane 6 into the lowest byte, as bit 6 is set for every lowercase
  // character but not '?' or '\n'
  //
  // we also mask by (1 << n) - 1 to ensure that only the first n bits are
  // retained, because the current line has length n
  let known = ((x >> 48) as u32) & ((1 << n) - 1);

  // planes 2, 3, and 4 form a unique identifying set for the characters roygbv,
  // so we shift these into bytes 0, 1, and 2
  let colors = (x >> 16) as u32;

  // known * 0x010101 replicates the known bitmask (8 bits) to 3 bytes, so we
  // only track known colors
  //
  // we then merge in the 8 bits of known into byte 3 of the output, as bytes 0,
  // 1, and 2 contain the identifying color information
  //
  // this allows us to merge compatible bit planes via bitwise OR
  (colors & (known * 0x010101)) | (known << 24)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// runs parse_word but with 2-parallelism by using neon on two independent u64s
fn parse_2words_neon(
  w0: u64,
  w1: u64,
  n0: usize,
  n1: usize,
) -> core::arch::aarch64::uint32x2_t {
  use core::arch::aarch64::*;

  // load w0 and w1 into two independent u64s
  let x = vsetq_lane_u64::<1>(w1, vdupq_n_u64(w0));

  // transpose two independent 8x8 bit matrices
  let t = vandq_u64(
    veorq_u64(x, vshrq_n_u64::<7>(x)),
    vdupq_n_u64(0x00aa_00aa_00aa_00aa),
  );
  let x = veorq_u64(x, veorq_u64(t, vshlq_n_u64::<7>(t)));

  let t = vandq_u64(
    veorq_u64(x, vshrq_n_u64::<14>(x)),
    vdupq_n_u64(0x0000_cccc_0000_cccc),
  );
  let x = veorq_u64(x, veorq_u64(t, vshlq_n_u64::<14>(t)));

  // conventional final transpose phase, which performs the third delta swap in
  // the scalar SWAR transpose
  // let t = vandq_u64(
  //   veorq_u64(x, vshrq_n_u64::<28>(x)),
  //   vdupq_n_u64(0x0000_0000_f0f0_f0f0),
  // );
  // let x = veorq_u64(x, veorq_u64(t, vshlq_n_u64::<28>(t)));

  // construct the length mask for each line
  // let mask = vset_lane_u32::<1>((1u32 << n1) - 1, vdup_n_u32((1u32 << n0) - 1));

  // extract and narrow the four relevant planes from both words
  // let known = vand_u32(vmovn_u64(vshrq_n_u64::<48>(x)), mask);
  // let colors = vmovn_u64(vshrq_n_u64::<16>(x));

  // combine the known bitmask with the color bits and perform the final or to
  // obtain two independent u32s
  // let colors = vand_u32(colors, vmul_u32(known, vdup_n_u32(0x010101)));
  // vorr_u32(colors, vshl_n_u32::<24>(known))

  // replace the above commented out code with a fused step
  //
  // the first two transpose steps (shifts by 7 and 14) transpose each of the
  // four 4x4 quadrants of the original 8x8 bit matrix
  //
  // consequently, each byte now contains two independent 4-bit fragments of the
  // final bit planes
  //
  // for 0 <= k < 4, the layout is:
  //
  //              high nibble           low nibble
  // byte k       plane k+4, chars 0-3  plane k, chars 0-3
  // byte k+4     plane k+4, chars 4-7  plane k, chars 4-7
  //
  // the previous final transpose stage (delta swap at 28) swaps relevant nibbles
  // between the two halves, constructing all eight bit planes
  //
  // however, we only need planes 2, 3, 4, and 6, so we can fuse the final
  // transpose step with the extraction and packing of the four planes we want
  //
  // each desired output plane requires two source bytes:
  //
  // plane  source bytes  relevant nibbles
  // 2      2, 6          low
  // 3      3, 7          low
  // 4      0, 4          high
  // 6      2, 6          high
  //
  // notice that planes 2 and 6 are constructed from the same pair of bytes, but
  // use different nibbles
  //
  // we gather these pairs into consecutive bytes using tbl, adding 8 to each
  // index for the second word
  const PLANES: [u8; 16] =
    [2, 6, 3, 7, 0, 4, 2, 6, 10, 14, 11, 15, 8, 12, 10, 14];

  // our final extraction uses shrn<4> on each u16
  // this keeps the middle two nibbles of every pair of bytes:
  //
  //     odd byte     even byte
  // +------+------+------+------+
  // | high | low  | high | low  |
  // +------+------+------+------+
  //        |             |
  //        +------+------+
  //        | high | low  |
  //        +------+------+
  //          output byte
  //
  // when both fragments are in the low nibble, we shift the even byte left
  // when both fragments are in the high nibble, we shift the odd byte right
  const PLANE_SHIFTS: [i8; 16] =
    [4, 0, 4, 0, 0, -4, 0, -4, 4, 0, 4, 0, 0, -4, 0, -4];

  // gather the byte pairs for the four desired planes of each line
  let x = vqtbl1q_u8(vreinterpretq_u8_u64(x), unsafe {
    vld1q_u8(PLANES.as_ptr())
  });

  // align the relevant nibbles for extraction
  let x = vshlq_u8(x, unsafe { vld1q_s8(PLANE_SHIFTS.as_ptr()) });

  // combine each pair of nibbles into an 8-bit plane
  //
  // the resulting eight bytes contain two independent u32s, each consisting of
  // three color planes and a known mask
  //
  // this replaces the final transpose stage and subsequent plane extraction
  // with just tbl, ushl, and shrn
  let packed = vreinterpret_u32_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(x)));

  // this is the length mask for each line, which excludes characters beyond
  // their respective newlines
  let mask = vset_lane_u32::<1>((1u32 << n1) - 1, vdup_n_u32((1u32 << n0) - 1));

  // restrict the known mask to the current line
  let known = vand_u32(vshr_n_u32::<24>(packed), mask);

  // replicate the known mask across all four bytes
  let known = vmul_u32(known, vdup_n_u32(0x0101_0101));

  // clear unknown colors and data beyond the current line
  vand_u32(packed, known)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// parses two lines, returning their packed bit matrices, the length of
// the first line, their combined length, and the sum of their periods
//
// SAFETY: ptr points to >= 18 readable bytes
unsafe fn parse_words_neon2(
  ptr: *const u8,
) -> (core::arch::aarch64::uint32x2_t, usize, usize, usize) {
  // SAFETY: >= 18 readable bytes
  let (w0, w1, n0, n1) = unsafe { load_2words(ptr) };
  let packed = parse_2words_neon(w0, w1, n0, n1);
  let a = shortest_period_small_neon2(packed);
  (packed, n0, n0 + n1, a)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// parses four lines into a Block, returning the block, character count,
// and sum of the four shortest period lengths
//
// SAFETY: ptr points to >= 36 readable bytes
unsafe fn parse_block_neon4(
  ptr: *const u8,
) -> (core::arch::aarch64::uint32x4_t, usize, usize) {
  // SAFETY: at least 36 readable bytes remain
  let (w0, w1, n0, n1) = unsafe { load_2words(ptr) };
  let n01 = n0 + n1;

  // SAFETY: the first pair consumes at most 18 bytes, leaving
  // at least 18 readable bytes
  let (w2, w3, n2, n3) = unsafe { load_2words(ptr.add(n01 + 2)) };

  let packed0 = parse_2words_neon(w0, w1, n0, n1);
  let packed1 = parse_2words_neon(w2, w3, n2, n3);

  let a =
    shortest_period_small_neon2(packed0) + shortest_period_small_neon2(packed1);
  let block = concat_words_neon4(packed0, packed1, n0, n01, n2);

  (block, n01 + n2 + n3, a)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// given two independent 4x8 bit matrices, join them into a single 4x16 bit
// matrix
fn concat_pair_neon(
  b: core::arch::aarch64::uint32x2_t,
  n0: usize,
) -> core::arch::aarch64::uint16x4_t {
  use core::arch::aarch64::*;

  // widen the eight 8-bit planes into eight 16-bit planes
  let planes = vmovl_u8(vreinterpret_u8_u32(b));

  // the lower and upper halves represent the first and second lines
  let lo = vget_low_u16(planes);
  let hi = vget_high_u16(planes);

  // shift each plane of the second line by the length of the first
  // and concatenate the corresponding planes
  vorr_u16(lo, vshl_u16(hi, vdup_n_s16(n0 as i16)))
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// given two independent bit matrices produced by parse_words_neon, pack them
// into a normal u64
fn concat_words_neon2(b: core::arch::aarch64::uint32x2_t, n0: usize) -> u64 {
  use core::arch::aarch64::*;
  // concat then extract
  vget_lane_u64::<0>(vreinterpret_u64_u16(concat_pair_neon(b, n0)))
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// concatenates four 4x8 bit matrices into a single Block
fn concat_words_neon4(
  a: core::arch::aarch64::uint32x2_t,
  b: core::arch::aarch64::uint32x2_t,
  n0: usize,
  n01: usize,
  n2: usize,
) -> core::arch::aarch64::uint32x4_t {
  use core::arch::aarch64::*;

  // concatenate each pair into four 16-bit planes, then widen
  // the intermediate results into four 32-bit planes
  let lo = vmovl_u16(concat_pair_neon(a, n0));
  let hi = vmovl_u16(concat_pair_neon(b, n2));

  // shift the second pair by the combined length of the first pair
  vorrq_u32(lo, vshlq_u32(hi, vdupq_n_s32(n01 as i32)))
}

#[inline]
// checks if the output of parse_word has a conflict by shifting the characters
// by `d` places
fn conflicts_small(b: u32, d: usize) -> bool {
  let known = b >> 24;

  // compare each bit plane to itself shifted by d
  // this effectively compares an input character at i to i + d
  let diff = b ^ (b >> d);

  // collapse the comparison results
  let diff = diff | (diff >> 8) | (diff >> 16);

  // if any difference was detected at known positions, we will have some set
  // bit which means the value is non-zero
  //
  // this eliminates bits that crossed bit plane boundaries from b >> d, as
  // known >> d has its highest d bits of its lowest byte cleared
  diff & known & (known >> d) != 0
}

#[inline]
// n limits the number of distances that are checked. we can always use n = 8,
// at the cost of running conflicts_small more than we need to
//
// SAFETY: n <= 8
unsafe fn shortest_period_small(b: u32, n: usize) -> usize {
  // this is a bitmask for invalid period lengths
  // if bit p - 1 is set, then some multiple of p caused conflicts_small to
  // return true
  let mut invalid = 0u8;

  // SAFETY: n <= DIVISORS.len()
  let divisors = unsafe { DIVISORS.get_unchecked(..n) };

  for (d, &divisors) in divisors.iter().enumerate().skip(1) {
    // if a conflict exists with distance d, then mask is 255
    // otherwise it is 0
    let mask = 0u8.wrapping_sub(conflicts_small(b, d) as u8);
    // we update the invalid mask with the now known invalid periods
    // this is the branchless equivalent of
    //
    // if conflicts_small(b, d) { invalid |= divisors; }
    invalid |= divisors & mask;
  }

  // extract the minimum non-conflicting length
  (!invalid).trailing_zeros() as usize + 1
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// run shortest_period_small except process all (d, divisors) at once
fn shortest_period_small_neon(b: u32) -> usize {
  use core::arch::aarch64::*;

  // SAFETY: both lookup tables contain 8 bytes
  let shifts = unsafe { vld1_s8(SHIFTS.as_ptr()) };

  // broadcast each bit plane across all 8 lanes
  let known = vdup_n_u8((b >> 24) as u8);
  let b0 = vdup_n_u8(b as u8);
  let b1 = vdup_n_u8((b >> 8) as u8);
  let b2 = vdup_n_u8((b >> 16) as u8);

  // compare the three color planes at all possible distances
  let d0 = veor_u8(b0, vshl_u8(b0, shifts));
  let d1 = veor_u8(b1, vshl_u8(b1, shifts));
  let d2 = veor_u8(b2, vshl_u8(b2, shifts));

  // compute differences
  let diff = vorr_u8(vorr_u8(d0, d1), d2);

  // restrict comparisons to pairs of known characters
  let known = vand_u8(known, vshl_u8(known, shifts));

  // vtst sets each lane to 255 iff diff & known is nonzero
  let conflicts = vtst_u8(diff, known);

  // convert conflicting distances into powers of two
  let weights = vreinterpret_u8_u64(vdup_n_u64(0x4020_1008_0402_0100));
  let weighted = vand_u8(conflicts, weights);

  // horizontally sum the weights to obtain a 7-bit conflict mask
  let c = vaddv_u8(weighted) as usize;

  // SAFETY: c <= 127
  unsafe { *PERIOD_LUT.get_unchecked(c) as usize }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
#[inline]
// runs shortest_period_small_neon except inside two independent u32s, packed in
// neon
//
// this also returns the sum of their period lengths
fn shortest_period_small_neon2(b: core::arch::aarch64::uint32x2_t) -> usize {
  use core::arch::aarch64::*;

  const B0: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 4, 4, 4, 4];
  const B1: [u8; 16] = [1, 1, 1, 1, 1, 1, 1, 1, 5, 5, 5, 5, 5, 5, 5, 5];
  const B2: [u8; 16] = [2, 2, 2, 2, 2, 2, 2, 2, 6, 6, 6, 6, 6, 6, 6, 6];
  const KNOWN: [u8; 16] = [3, 3, 3, 3, 3, 3, 3, 3, 7, 7, 7, 7, 7, 7, 7, 7];

  // SAFETY: the SHIFTS tables contains the required number of bytes
  let shifts = unsafe { vld1_s8(SHIFTS.as_ptr()) };
  let shifts = vcombine_s8(shifts, shifts);

  // place the two packed words into a 128-bit lookup table
  let b = vreinterpret_u8_u32(b);
  let b = vcombine_u8(b, b);

  // broadcast the planes of each line into their respective 8 lanes
  // SAFETY: each lookup index table contains 16 bytes
  let b0 = vqtbl1q_u8(b, unsafe { vld1q_u8(B0.as_ptr()) });
  let b1 = vqtbl1q_u8(b, unsafe { vld1q_u8(B1.as_ptr()) });
  let b2 = vqtbl1q_u8(b, unsafe { vld1q_u8(B2.as_ptr()) });
  let known = vqtbl1q_u8(b, unsafe { vld1q_u8(KNOWN.as_ptr()) });

  // compare the three color planes of both matrices at all possible distances
  let d0 = veorq_u8(b0, vshlq_u8(b0, shifts));
  let d1 = veorq_u8(b1, vshlq_u8(b1, shifts));
  let d2 = veorq_u8(b2, vshlq_u8(b2, shifts));

  // compute differences
  let diff = vorrq_u8(vorrq_u8(d0, d1), d2);

  // restrict comparisons to pairs of known characters
  let known = vandq_u8(known, vshlq_u8(known, shifts));

  // compute conflicts, each byte is either 00 or ff
  let conflicts = vtstq_u8(diff, known);

  // these weights are used to turn the conflicts into a power of 2
  // representation of the conflict distance
  let weights = vreinterpretq_u8_u64(vdupq_n_u64(0x4020_1008_0402_0100));
  let weighted = vandq_u8(conflicts, weights);

  // add the power of 2 represented conflicts together, computing an index we
  // can use to extract via PERIOD_LUT
  let sums = vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(weighted)));

  let c0 = vgetq_lane_u64::<0>(sums) as usize;
  let c1 = vgetq_lane_u64::<1>(sums) as usize;

  // SAFETY: each sum is at most 127
  unsafe {
    *PERIOD_LUT.get_unchecked(c0) as usize
      + *PERIOD_LUT.get_unchecked(c1) as usize
  }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
// helper struct that keeps track of the 4 planes we are interested in, 64 bits
// at a time
struct Block {
  b0: u64,
  b1: u64,
  b2: u64,
  known: u64,
}

impl Block {
  #[inline]
  // converts a small bit plane into a large bit plane, by extracting each group
  // of 8 bits
  fn from_small(b: u32) -> Self {
    Self {
      known: (b >> 24) as u64,
      b0: (b as u8) as u64,
      b1: ((b >> 8) as u8) as u64,
      b2: ((b >> 16) as u8) as u64,
    }
  }

  #[inline]
  // converts a medium bit plane into a large bit plane, by extracting each group
  // of 16 bits
  fn from_medium(b: u64) -> Self {
    Self {
      known: b >> 48,
      b0: (b as u16) as u64,
      b1: ((b >> 16) as u16) as u64,
      b2: ((b >> 32) as u16) as u64,
    }
  }

  #[inline]
  fn shl(self, r: usize) -> Self {
    Self {
      known: self.known << r,
      b0: self.b0 << r,
      b1: self.b1 << r,
      b2: self.b2 << r,
    }
  }

  #[inline]
  fn shr(self, r: usize) -> Self {
    Self {
      known: self.known >> r,
      b0: self.b0 >> r,
      b1: self.b1 >> r,
      b2: self.b2 >> r,
    }
  }

  #[inline]
  // this performs the exact same test as conflicts_small, just with 3 separately
  // named 64-bit bit planes
  fn conflicts(self, other: Self) -> bool {
    let diff =
      (self.b0 ^ other.b0) | (self.b1 ^ other.b1) | (self.b2 ^ other.b2);

    diff & self.known & other.known != 0
  }

  #[inline]
  fn merge(&mut self, other: Self) {
    self.known |= other.known;
    self.b0 |= other.b0;
    self.b1 |= other.b1;
    self.b2 |= other.b2;
  }

  #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
  #[target_feature(enable = "neon")]
  #[inline]
  fn merge_shifted_neon(
    &mut self,
    lo: core::arch::aarch64::uint64x2_t,
    hi: core::arch::aarch64::uint64x2_t,
    r: i64,
  ) {
    use core::arch::aarch64::*;

    let shift = vdupq_n_s64(r);
    let lo = vshlq_u64(lo, shift);
    let hi = vshlq_u64(hi, shift);

    let ptr = (self as *mut Self).cast::<u64>();

    // SAFETY: Block contains four consecutive u64s
    unsafe {
      vst1q_u64(ptr, vorrq_u64(vld1q_u64(ptr), lo));
      vst1q_u64(ptr.add(2), vorrq_u64(vld1q_u64(ptr.add(2)), hi));
    }
  }
}

struct Pattern {
  blocks: Vec<Block>,
  len: usize,
}

impl Pattern {
  fn new(capacity: usize) -> Self {
    Self {
      // we allocate an extra block at the end for unaligned loads near the end
      blocks: vec![Block::default(); capacity.div_ceil(64) + 1],
      len: 0,
    }
  }

  #[inline]
  // SAFETY: n <= 8 and sufficient capacity remains, excluding the ending block
  unsafe fn append(&mut self, b: u32, n: usize) {
    unsafe { self.append_block(Block::from_small(b), n) };
  }

  #[inline]
  // SAFETY: n <= 16 and sufficient capacity remains, excluding the ending block
  unsafe fn append_medium(&mut self, b: u64, n: usize) {
    unsafe { self.append_block(Block::from_medium(b), n) };
  }

  #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
  #[target_feature(enable = "neon")]
  #[inline]
  // SAFETY: n <= 32 and sufficient capacity remains, excluding the ending block
  unsafe fn append_neon(
    &mut self,
    b: core::arch::aarch64::uint32x4_t,
    n: usize,
  ) {
    use core::arch::aarch64::*;

    let q = self.len / 64;
    let r = self.len % 64;

    // widen four 32-bit planes into four 64-bit planes
    let lo = vmovl_u32(vget_low_u32(b));
    let hi = vmovl_high_u32(b);

    // SAFETY: sufficient capacity remains
    unsafe { self.blocks.get_unchecked_mut(q) }
      .merge_shifted_neon(lo, hi, r as i64);

    if r + n > 64 {
      // SAFETY: sufficient capacity remains
      unsafe { self.blocks.get_unchecked_mut(q + 1) }.merge_shifted_neon(
        lo,
        hi,
        r as i64 - 64,
      );
    }

    self.len += n;
  }

  #[inline]
  // appends a block of up to 64 characters
  //
  // SAFETY:
  // 1. n <= 64
  // 2. self.len points into an allocated data block
  // 3. space for n characters remains, excluding the ending block
  unsafe fn append_block(&mut self, b: Block, n: usize) {
    let q = self.len / 64;
    let r = self.len % 64;

    // SAFETY: the available capacity guarantees q is a data block
    unsafe { self.blocks.get_unchecked_mut(q) }.merge(b.shl(r));

    if r + n > 64 {
      // SAFETY: the available capacity guarantees q + 1 is also a data block
      unsafe { self.blocks.get_unchecked_mut(q + 1) }.merge(b.shr(64 - r));
    }

    self.len += n;
  }

  #[inline]
  // SAFETY: i < self.len
  unsafe fn load(&self, i: usize) -> Block {
    let q = i / 64;
    let r = i % 64;

    // SAFETY: all callers load at positions strictly below len
    // append also never writes into our extra ending block, so q is a data block
    let mut b = unsafe { *self.blocks.get_unchecked(q) };

    if r != 0 {
      b = b.shr(r);

      // SAFETY: q is a data block, so q + 1 is also a data block or our extra
      // ending block
      let hi = unsafe { *self.blocks.get_unchecked(q + 1) };
      b.merge(hi.shl(64 - r));
    }

    b
  }

  #[inline]
  // tests if p is a valid period, short circuiting early as soon as a conflict
  // is found
  //
  // SAFETY: 0 < p < self.len
  unsafe fn valid_period(&self, p: usize) -> bool {
    let n = self.len;
    let end = p.min(n - p);
    let mut r = 0;

    while r < end {
      let mask = u64::MAX >> (64 - (p - r).min(64));

      // SAFETY: r < p < n
      let mut acc = unsafe { self.load(r) };
      acc.known &= mask;

      let mut i = r + p;
      while i < n {
        // SAFETY: i < n
        let mut b = unsafe { self.load(i) };
        b.known &= mask;

        if acc.conflicts(b) {
          return false;
        }

        acc.merge(b);
        i += p;
      }

      r += 64;
    }

    true
  }

  // test candidate periods in increasing order
  fn shortest_period(&self) -> usize {
    (1..self.len)
      // SAFETY: the range enforces 0 < p < self.len
      .find(|&p| unsafe { self.valid_period(p) })
      .unwrap_or(self.len)
  }
}

struct Input {
  a: i64,
  b: i64,
}

#[inline]
// SAFETY: space for n characters must remain inside pattern.blocks, excluding
// the ending block
unsafe fn consume_line<const NEON: bool>(
  pattern: &mut Pattern,
  a: &mut usize,
  word: u64,
) -> usize {
  let n = line_len(word);
  let b = parse_word(word, n);

  #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
  {
    *a += if NEON {
      // SAFETY: neon is guaranteed by the target
      unsafe { shortest_period_small_neon(b) }
    } else {
      // SAFETY: line_len returns <= 8
      unsafe { shortest_period_small(b, n) }
    };
  }

  #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
  {
    // SAFETY: line_len returns <= 8
    *a += unsafe { shortest_period_small(b, n) };
  }

  // SAFETY: n <= 8 and the space validity of pattern.blocks is part of our
  // safety contract
  unsafe { pattern.append(b, n) };
  n + 1
}

#[inline]
// this is the core SWAR parser
// it reads bytes, tries to find a newline, and then converts that line into a
// result we want to accumulate for part a
//
// SAFETY: pattern has room for the remaining characters
unsafe fn parse_tail<const NEON: bool>(
  input: &[u8],
  pattern: &mut Pattern,
  mut a: usize,
) -> usize {
  let ptr = input.as_ptr();
  let mut i = 0;

  while i + 8 <= input.len() {
    // SAFETY: >= eight readable bytes remain
    let word =
      u64::from_le(unsafe { ptr.add(i).cast::<u64>().read_unaligned() });

    // SAFETY: part of our safety contract
    i += unsafe { consume_line::<NEON>(pattern, &mut a, word) };
  }

  let mut tail = [0; 8];
  tail[..input.len() - i].copy_from_slice(&input[i..]);
  let mut word = u64::from_le_bytes(tail);

  while word != 0 {
    // SAFETY: part of our safety contract
    let consumed = unsafe { consume_line::<NEON>(pattern, &mut a, word) };
    word = word.checked_shr((8 * consumed) as u32).unwrap_or(0);
  }

  a
}

fn parse_swar(input: &[u8]) -> Input {
  let mut pattern = Pattern::new(input.len());

  // SAFETY: Pattern::new allocates enough space
  let a = unsafe { parse_tail::<false>(input, &mut pattern, 0) };

  Input {
    a: a as i64,
    b: pattern.shortest_period() as i64,
  }
}

// neon4 is faster
// #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
// fn parse_neon2(input: &[u8]) -> Input {
//   let mut pattern = Pattern::new(input.len());
//   let ptr = input.as_ptr();
//   let mut i = 0;
//   let mut a = 0;
//
//   // process two lines simultaneously
//   while i + 18 <= input.len() {
//     // SAFETY: >= 18 bytes remain
//     let (packed, n0, n, sum) = unsafe { parse_words_neon2(ptr.add(i)) };
//     a += sum;
//
//     // SAFETY: neon is guaranteed by the target
//     let joined = unsafe { concat_words_neon2(packed, n0) };
//
//     // SAFETY: n <= 16 and Pattern::new allocates enough
//     unsafe { pattern.append_medium(joined, n) };
//
//     i += n + 2;
//   }
//
//   // SAFETY: i <= input.len()
//   let tail = unsafe { input.get_unchecked(i..) };
//
//   // SAFETY: Pattern::new allocates enough
//   a = unsafe { parse_tail::<true>(tail, &mut pattern, a) };
//   Input {
//     a: a as i64,
//     b: pattern.shortest_period() as i64,
//   }
// }

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn parse_neon4(input: &[u8]) -> Input {
  let mut pattern = Pattern::new(input.len());
  let ptr = input.as_ptr();
  let mut i = 0;
  let mut a = 0;

  // process 4 lines simultaneously
  while i + 36 <= input.len() {
    // SAFETY: >= 36 bytes remain
    let (joined, n, sum) = unsafe { parse_block_neon4(ptr.add(i)) };
    a += sum;

    // SAFETY: n <= 64 and Pattern::new allocates enough
    unsafe { pattern.append_neon(joined, n) };

    i += n + 4;
  }

  // process remaining pairs of lines using 2-line neon
  while i + 18 <= input.len() {
    // SAFETY: >= 18 bytes remain
    let (packed, n0, n, sum) = unsafe { parse_words_neon2(ptr.add(i)) };
    a += sum;

    // SAFETY: neon is guaranteed by the target
    let joined = unsafe { concat_words_neon2(packed, n0) };

    // SAFETY: n <= 16 and Pattern::new allocates enough
    unsafe { pattern.append_medium(joined, n) };

    i += n + 2;
  }

  // SAFETY: i <= input.len()
  let tail = unsafe { input.get_unchecked(i..) };

  // SAFETY: Pattern::new allocates enough
  a = unsafe { parse_tail::<true>(tail, &mut pattern, a) };

  Input {
    a: a as i64,
    b: pattern.shortest_period() as i64,
  }
}

fn solve_a(input: &Input) -> Solution {
  Solution::Number(input.a)
}

fn solve_b(input: &Input) -> Solution {
  Solution::Number(input.b)
}

impl_solver_named!(SOLVER_SWAR, 4, "swar", parse_swar, solve_a, solve_b);
// #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
// impl_solver_named!(SOLVER_NEON2, 4, "neon2", parse_neon2, solve_a, solve_b);
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
impl_solver_named!(SOLVER_NEON4, 4, "neon4", parse_neon4, solve_a, solve_b);
