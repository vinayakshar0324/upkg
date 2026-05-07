use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: OperatingSystem,
    pub distro: Option<String>,
    pub version: Option<String>,
    pub arch: String,
    pub kernel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OperatingSystem {
    Linux,
    MacOs,
    Bsd,
    Unknown(String),
}

impl fmt::Display for OperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Linux => f.write_str("Linux"),
            Self::MacOs => f.write_str("macOS"),
            Self::Bsd => f.write_str("BSD"),
            Self::Unknown(value) => f.write_str(value),
        }
    }
}
