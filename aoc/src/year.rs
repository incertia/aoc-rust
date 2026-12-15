use std::io::{Read, Write};

use criterion::Criterion;
use regex::Regex;
use reqwest::blocking::Client;

use crate::{AdventDaySolver, AdventRuntimeError};

#[derive(Clone, Copy, Debug, Default, Hash)]
pub struct AdventYearSolver {
  year: i64,
  solvers: &'static [AdventDaySolver],
}

fn load_input(year: i64, day: i64) -> Result<Vec<u8>, AdventRuntimeError> {
  let cache: std::path::PathBuf = format!(".aoc-cache/{}/{}", year, day).into();
  Ok(if cache.exists() {
    std::fs::read(cache)?
  } else {
    println!(
      "cache not found at {}, trying to download input instead",
      cache.display(),
    );

    let mut session = String::with_capacity(256);
    let mut f = match std::fs::File::open(".session") {
      Ok(f) => Ok(f),
      Err(e) => {
        println!("unable to open session cookie at .session");
        Err(e)
      }
    }?;
    f.read_to_string(&mut session)?;
    drop(f);

    let url = format!("https://adventofcode.com/{}/day/{}/input", year, day);
    let buf: Vec<u8> = Client::new()
      .get(url)
      .header(
        reqwest::header::COOKIE,
        format!("session={}", session.trim()),
      )
      .send()?
      .bytes()?
      // i swear to god if this allocates i will do something unspeakable
      .into();

    println!("got {} bytes... saving to cache", buf.len());

    // serialize to cache
    // SAFETY: cache/{}/{} definitely has a parent when formatted with ints
    std::fs::create_dir_all(unsafe { cache.parent().unwrap_unchecked() })?;
    let mut f = std::fs::File::create_new(cache)?;
    f.write_all(&buf)?;
    drop(f);

    buf
  })
}

impl AdventYearSolver {
  pub const fn new(year: i64, solvers: &'static [AdventDaySolver]) -> Self {
    Self { year, solvers }
  }

  pub const fn year(&self) -> i64 {
    self.year
  }

  pub fn run(
    &self,
    day: i64,
    filter: Option<&Regex>,
  ) -> Result<(), AdventRuntimeError> {
    let input = load_input(self.year, day)?;

    let mut ran = 0;
    for s in self.solvers.iter().filter(|s| s.day() == day) {
      // if the filter doesn't match, skip this solver
      if filter.is_some_and(|f| !f.is_match(s.name())) {
        continue;
      }

      let report = s.run(&input);
      ran += 1;
      println!("report for {}", s.name());
      print!("{report}");
    }

    println!("ran {} solver{}", ran, if ran == 1 { "" } else { "s" });

    Ok(())
  }

  fn bench_day(
    &self,
    day: i64,
    criterion: &mut Criterion,
  ) -> Result<(), AdventRuntimeError> {
    let input = load_input(self.year, day)?;

    for s in self.solvers.iter().filter(|s| s.day() == day) {
      let name = format!("{}/{:02}/{}", self.year, day, s.name());
      s.bench(&input, criterion, &name);
    }

    Ok(())
  }

  pub fn bench(
    &self,
    criterion: &mut Criterion,
  ) -> Result<(), AdventRuntimeError> {
    let mut days = self.solvers.iter().map(|s| s.day()).collect::<Vec<_>>();
    days.sort_unstable();
    days.dedup();

    for day in days {
      self.bench_day(day, criterion)?;
    }

    Ok(())
  }
}
