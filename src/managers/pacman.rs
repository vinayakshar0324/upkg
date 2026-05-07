use anyhow::Result;
use async_trait::async_trait;

use crate::managers::PackageManager;
use crate::models::{ManagerKind, Package};
use crate::utils::run_command;

pub struct PacmanManager;

#[async_trait]
impl PackageManager for PacmanManager {
    fn kind(&self) -> ManagerKind {
        ManagerKind::Pacman
    }

    async fn list_installed(&self) -> Result<Vec<Package>> {
        let output = run_command("pacman", ["-Qi"]).await?;
        Ok(parse_pacman_output(&output))
    }
}

fn parse_pacman_output(output: &str) -> Vec<Package> {
    output
        .split("\n\n")
        .filter_map(|entry| {
            let mut name = None;
            let mut version = None;
            let mut arch = None;
            let mut description = None;

            for line in entry.lines() {
                if let Some((key, value)) = line.split_once(':') {
                    let key = key.trim();
                    let value = value.trim();
                    match key {
                        "Name" => name = Some(value.to_string()),
                        "Version" => version = Some(value.to_string()),
                        "Architecture" => {
                            if !value.is_empty() {
                                arch = Some(value.to_string());
                            }
                        }
                        "Description" => {
                            if !value.is_empty() {
                                description = Some(value.to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }

            Some(Package {
                name: name?,
                version: version?,
                manager: ManagerKind::Pacman.to_string(),
                arch,
                description,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_pacman_output;

    #[test]
    fn parses_pacman_blocks() {
        let output = "\
Name            : ripgrep
Version         : 14.1.1-1
Description     : A search tool
Architecture    : x86_64
";
        let packages = parse_pacman_output(output);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "ripgrep");
        assert_eq!(packages[0].manager, "pacman");
    }
}
