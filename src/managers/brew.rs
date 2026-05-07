use anyhow::Result;
use async_trait::async_trait;
use serde::Deserialize;

use crate::managers::PackageManager;
use crate::models::{ManagerKind, Package};
use crate::utils::run_command;

pub struct BrewManager;

#[async_trait]
impl PackageManager for BrewManager {
    fn kind(&self) -> ManagerKind {
        ManagerKind::Brew
    }

    async fn list_installed(&self) -> Result<Vec<Package>> {
        let output = run_command("brew", ["info", "--installed", "--json=v2"]).await?;
        let parsed: BrewInfoResponse = serde_json::from_str(&output)?;

        let mut packages = Vec::new();

        for formula in parsed.formulae {
            let version = formula
                .installed
                .first()
                .map(|item| item.version.clone())
                .or(formula.versions.stable)
                .unwrap_or_else(|| "unknown".to_string());

            packages.push(Package {
                name: formula.name,
                version,
                manager: ManagerKind::Brew.to_string(),
                arch: None,
                description: formula.desc,
            });
        }

        for cask in parsed.casks {
            packages.push(Package {
                name: cask.token,
                version: cask.version,
                manager: ManagerKind::Brew.to_string(),
                arch: None,
                description: cask.desc,
            });
        }

        Ok(packages)
    }
}

#[derive(Debug, Deserialize)]
struct BrewInfoResponse {
    #[serde(default)]
    formulae: Vec<BrewFormula>,
    #[serde(default)]
    casks: Vec<BrewCask>,
}

#[derive(Debug, Deserialize)]
struct BrewFormula {
    name: String,
    desc: Option<String>,
    versions: BrewVersions,
    #[serde(default)]
    installed: Vec<BrewInstalled>,
}

#[derive(Debug, Deserialize)]
struct BrewVersions {
    stable: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BrewInstalled {
    version: String,
}

#[derive(Debug, Deserialize)]
struct BrewCask {
    token: String,
    version: String,
    desc: Option<String>,
}
