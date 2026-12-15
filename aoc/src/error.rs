#[derive(Debug)]
pub enum AdventRuntimeError {
  Io(std::io::Error),
  Regex(regex::Error),
  Reqwest(reqwest::Error),
  UnknownYear(i64),
}

impl From<std::io::Error> for AdventRuntimeError {
  fn from(value: std::io::Error) -> Self {
    Self::Io(value)
  }
}

impl From<regex::Error> for AdventRuntimeError {
  fn from(value: regex::Error) -> Self {
    Self::Regex(value)
  }
}

impl From<reqwest::Error> for AdventRuntimeError {
  fn from(value: reqwest::Error) -> Self {
    Self::Reqwest(value)
  }
}
