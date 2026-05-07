use anyhow::Result;
use async_trait::async_trait;

use crate::managers::PackageManager;
use crate::models::{ManagerKind, Package};
use crate::utils::run_command;

pub struct AptManager;

#[async_trait]
impl PackageManager for AptManager {
    fn kind(&self) -> ManagerKind {
        ManagerKind::Apt
    }

    async fn list_installed(&self) -> Result<Vec<Package>> {
        let output = run_command(
            "dpkg-query",
            [
                "-W",
                "-f=${Package}\t${Version}\t${Architecture}\t${binary:Summary}\n",
            ],
        )
        .await?;

        Ok(parse_apt_output(&output))
    }
}

fn parse_apt_output(output: &str) -> Vec<Package> {
    output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let mut parts = line.splitn(4, '\t');
            Some(Package {
                name: parts.next()?.trim().to_string(),
                version: parts.next()?.trim().to_string(),
                manager: ManagerKind::Apt.to_string(),
                arch: parts
                    .next()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(ToOwned::to_owned),
                description: parts
                    .next()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(ToOwned::to_owned),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_apt_output;

    #[test]
    fn parses_dpkg_query_rows() {
        let packages = parse_apt_output("curl\t8.9.1\tamd64\tCommand line tool\n");
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "curl");
        assert_eq!(packages[0].version, "8.9.1");
        assert_eq!(packages[0].arch.as_deref(), Some("amd64"));
    }
}
