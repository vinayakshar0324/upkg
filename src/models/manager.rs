use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ManagerKind {
    Apt,
    Pacman,
    Dnf,
    Brew,
}

impl ManagerKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Apt => "apt",
            Self::Pacman => "pacman",
            Self::Dnf => "dnf",
            Self::Brew => "brew",
        }
    }
}

impl fmt::Display for ManagerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ManagerKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "apt" => Ok(Self::Apt),
            "pacman" => Ok(Self::Pacman),
            "dnf" => Ok(Self::Dnf),
            "brew" => Ok(Self::Brew),
            other => Err(format!("unsupported manager: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedManager {
    pub kind: ManagerKind,
    pub path: PathBuf,
}

impl DetectedManager {
    pub fn name(&self) -> &'static str {
        self.kind.as_str()
    }
}
