use anyhow::Result;
use async_trait::async_trait;

use crate::managers::PackageManager;
use crate::models::{ManagerKind, Package};
use crate::utils::run_command;

pub struct DnfManager;

#[async_trait]
impl PackageManager for DnfManager {
    fn kind(&self) -> ManagerKind {
        ManagerKind::Dnf
    }

    async fn list_installed(&self) -> Result<Vec<Package>> {
        let output = match run_command(
            "dnf",
            [
                "repoquery",
                "--installed",
                "--qf",
                "%{name}\t%{version}-%{release}\t%{arch}\t%{summary}",
            ],
        )
        .await
        {
            Ok(output) => output,
            Err(_) => {
                run_command(
                    "rpm",
                    [
                        "-qa",
                        "--qf",
                        "%{NAME}\t%{VERSION}-%{RELEASE}\t%{ARCH}\t%{SUMMARY}\n",
                    ],
                )
                .await?
            }
        };

        Ok(parse_delimited_output(&output, ManagerKind::Dnf))
    }
}

fn parse_delimited_output(output: &str, kind: ManagerKind) -> Vec<Package> {
    output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let mut parts = line.splitn(4, '\t');
            Some(Package {
                name: parts.next()?.trim().to_string(),
                version: parts.next()?.trim().to_string(),
                manager: kind.to_string(),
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
