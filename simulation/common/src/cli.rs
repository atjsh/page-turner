//! Product names and sweep partitions. Run power --help or radio --help.
use anyhow::Result;
use clap::ValueEnum;
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Product {
    /// XC8110. JLCPCB solders the small parts.
    Prod2Sm,
    /// LP0701 MOSFET at the high, typical and low end of its threshold.
    Prod2Th,
    SplitLeft,
    SplitRight,
    /// Both halves joined by USB-C, powered through the right half.
    SplitPair,
}

pub fn finish(res: Result<bool>) -> ExitCode {
    match res {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

/// Consecutive slices preserve the order of an unpartitioned run.
#[derive(Debug, Clone, Copy)]
pub struct Part(usize, usize);
impl std::str::FromStr for Part {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        let (i, n) = s
            .split_once('/')
            .ok_or_else(|| anyhow::anyhow!("expected INDEX/TOTAL"))?;
        let (i, n) = (i.parse()?, n.parse()?);
        anyhow::ensure!(i > 0 && i <= n, "1 <= INDEX <= TOTAL required");
        Ok(Self(i, n))
    }
}
impl Part {
    pub fn slice<T>(self, v: &[T]) -> Result<&[T]> {
        Ok(&v[self.range(v.len())?])
    }
    pub fn range(self, count: usize) -> Result<std::ops::Range<usize>> {
        anyhow::ensure!(self.1 <= count, "only {count} cases");
        Ok((self.0 - 1) * count / self.1..self.0 * count / self.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consecutive_slices_cover_every_regulator_once() {
        let cases: Vec<_> = (1..=48)
            .flat_map(|i| Part(i, 48).range(860).unwrap())
            .collect();
        assert_eq!(cases, (0..860).collect::<Vec<_>>());
        assert!("0/2".parse::<Part>().is_err());
        assert!("1/0".parse::<Part>().is_err());
        assert!(Part(1, 4).range(3).is_err());
    }
}
