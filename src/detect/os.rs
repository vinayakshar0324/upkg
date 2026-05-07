use std::collections::HashMap;
use std::env;

use anyhow::{Context, Result};
use tokio::fs;

use crate::models::{OperatingSystem, SystemInfo};
use crate::utils::run_command;

pub async fn detect_system() -> Result<SystemInfo> {
    let arch = env::consts::ARCH.to_string();
    let family = env::consts::OS;

    match family {
        "linux" => detect_linux(arch).await,
        "macos" => detect_macos(arch).await,
        other => detect_unix_fallback(other.to_string(), arch).await,
    }
}

async fn detect_linux(arch: String) -> Result<SystemInfo> {
    let release = fs::read_to_string("/etc/os-release")
        .await
        .context("failed to read /etc/os-release")?;
    let values = parse_os_release(&release);
    let kernel = run_command("uname", ["-r"]).await.ok();

    Ok(SystemInfo {
        os: OperatingSystem::Linux,
        distro: values
            .get("PRETTY_NAME")
            .cloned()
            .or_else(|| values.get("NAME").cloned()),
        version: values
            .get("VERSION_ID")
            .cloned()
            .or_else(|| values.get("VERSION").cloned()),
        arch,
        kernel,
    })
}

async fn detect_macos(arch: String) -> Result<SystemInfo> {
    let distro = run_command("sw_vers", ["-productName"]).await?;
    let version = run_command("sw_vers", ["-productVersion"]).await?;
    let kernel = run_command("uname", ["-r"]).await.ok();

    Ok(SystemInfo {
        os: OperatingSystem::MacOs,
        distro: Some(distro),
        version: Some(version),
        arch,
        kernel,
    })
}

async fn detect_unix_fallback(raw_name: String, arch: String) -> Result<SystemInfo> {
    let uname = run_command("uname", ["-s"])
        .await
        .unwrap_or(raw_name.clone());
    let kernel = run_command("uname", ["-r"]).await.ok();

    let os = if uname.to_ascii_lowercase().contains("bsd") {
        OperatingSystem::Bsd
    } else {
        OperatingSystem::Unknown(uname.clone())
    };

    Ok(SystemInfo {
        os,
        distro: Some(uname),
        version: None,
        arch,
        kernel,
    })
}

fn parse_os_release(contents: &str) -> HashMap<String, String> {
    contents
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }

            let (key, value) = trimmed.split_once('=')?;
            Some((key.to_string(), strip_quotes(value).to_string()))
        })
        .collect()
}

fn strip_quotes(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::parse_os_release;

    #[test]
    fn parses_os_release_values() {
        let parsed = parse_os_release(
            r#"
NAME="Ubuntu"
VERSION="24.04.1 LTS (Noble Numbat)"
ID=ubuntu
VERSION_ID="24.04"
PRETTY_NAME="Ubuntu 24.04.1 LTS"
"#,
        );

        assert_eq!(parsed.get("NAME").map(String::as_str), Some("Ubuntu"));
        assert_eq!(
            parsed.get("PRETTY_NAME").map(String::as_str),
            Some("Ubuntu 24.04.1 LTS")
        );
        assert_eq!(parsed.get("VERSION_ID").map(String::as_str), Some("24.04"));
    }
}
