use anyhow::Result;

use crate::models::{DetectedManager, ManagerKind};

pub async fn detect_package_managers() -> Result<Vec<DetectedManager>> {
    let mut detected = Vec::new();

    for kind in [
        ManagerKind::Apt,
        ManagerKind::Pacman,
        ManagerKind::Dnf,
        ManagerKind::Brew,
    ] {
        if let Ok(path) = which::which(kind.as_str()) {
            detected.push(DetectedManager { kind, path });
        }
    }

    Ok(detected)
}
