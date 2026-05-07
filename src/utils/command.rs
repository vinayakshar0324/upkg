use std::ffi::OsStr;

use anyhow::{Context, Result, bail};
use tokio::process::Command;

pub async fn run_command<I, S>(program: &str, args: I) -> Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = Command::new(program)
        .args(args)
        .output()
        .await
        .with_context(|| format!("failed to spawn {program}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        bail!("{program} exited with {}: {stderr}", output.status);
    }

    Ok(String::from_utf8(output.stdout)
        .context("command returned non-UTF-8 output")?
        .trim()
        .to_string())
}
