use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub manager: String,
    pub arch: Option<String>,
    pub description: Option<String>,
}
