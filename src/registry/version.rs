use std::fmt::Debug;

use crate::prelude::*;

// TODO: implement reflect on this
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Version(pub semver::Version);

impl Debug for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&self.0, f)
    }
}
impl Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}
impl Default for Version {
    fn default() -> Self {
        Self(semver::Version::new(0, 0, 1))
    }
}
impl FromStr for Version {
    type Err = semver::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        semver::Version::from_str(s).map(Self)
    }
}
