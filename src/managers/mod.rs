use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use tokio::task::JoinSet;

mod apt;
mod brew;
mod dnf;
mod pacman;

use apt::AptManager;
use brew::BrewManager;
use dnf::DnfManager;
use pacman::PacmanManager;

use crate::models::{DetectedManager, ManagerKind, Package};

#[async_trait]
pub trait PackageManager: Send + Sync {
    fn kind(&self) -> ManagerKind;

    fn name(&self) -> &'static str {
        self.kind().as_str()
    }

    async fn list_installed(&self) -> Result<Vec<Package>>;
}

pub type DynPackageManager = Arc<dyn PackageManager>;

#[derive(Debug, Default)]
pub struct Inventory {
    pub packages: Vec<Package>,
    pub warnings: Vec<String>,
}

pub fn instantiate_managers(detected: &[DetectedManager]) -> Vec<DynPackageManager> {
    detected
        .iter()
        .filter_map(|manager| match manager.kind {
            ManagerKind::Apt => Some(Arc::new(AptManager) as DynPackageManager),
            ManagerKind::Pacman => Some(Arc::new(PacmanManager) as DynPackageManager),
            ManagerKind::Dnf => Some(Arc::new(DnfManager) as DynPackageManager),
            ManagerKind::Brew => Some(Arc::new(BrewManager) as DynPackageManager),
        })
        .collect()
}

pub async fn collect_packages(
    managers: &[DynPackageManager],
    filter: Option<ManagerKind>,
) -> Inventory {
    let mut join_set = JoinSet::new();

    for manager in managers {
        if filter.is_some_and(|requested| requested != manager.kind()) {
            continue;
        }

        let manager = Arc::clone(manager);
        join_set.spawn(async move {
            let name = manager.name().to_string();
            let packages = manager.list_installed().await;
            (name, packages)
        });
    }

    let mut inventory = Inventory::default();

    while let Some(result) = join_set.join_next().await {
        match result {
            Ok((_name, Ok(mut packages))) => inventory.packages.append(&mut packages),
            Ok((name, Err(error))) => inventory.warnings.push(format!("{name}: {error}")),
            Err(error) => inventory
                .warnings
                .push(format!("task join failure: {error}")),
        }
    }

    inventory.packages.sort_by(|left, right| {
        left.manager
            .cmp(&right.manager)
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.version.cmp(&right.version))
    });

    inventory
}
