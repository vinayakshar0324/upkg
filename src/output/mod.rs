use anyhow::Result;
use serde::Serialize;
use tabled::settings::Style;
use tabled::{Table, Tabled};

use crate::models::{DetectedManager, Package, SystemInfo};

#[derive(Tabled)]
struct ManagerRow {
    manager: String,
    path: String,
}

#[derive(Tabled)]
struct PackageRow {
    name: String,
    version: String,
    manager: String,
    arch: String,
    description: String,
}

pub fn print_detect_report(system: &SystemInfo, managers: &[DetectedManager]) {
    println!("System");
    println!("  OS: {}", system.os);
    println!(
        "  Distro: {}",
        system.distro.as_deref().unwrap_or("unknown")
    );
    println!(
        "  Version: {}",
        system.version.as_deref().unwrap_or("unknown")
    );
    println!("  Arch: {}", system.arch);
    println!(
        "  Kernel: {}",
        system.kernel.as_deref().unwrap_or("unknown")
    );
    println!();
    print_managers(managers);
}

pub fn print_managers(managers: &[DetectedManager]) {
    if managers.is_empty() {
        println!("No supported package managers detected.");
        return;
    }

    let rows = managers
        .iter()
        .map(|manager| ManagerRow {
            manager: manager.name().to_string(),
            path: manager.path.display().to_string(),
        })
        .collect::<Vec<_>>();

    let table = Table::new(rows).with(Style::rounded()).to_string();
    println!("{table}");
}

pub fn print_packages_table(packages: &[Package]) {
    if packages.is_empty() {
        println!("No packages found.");
        return;
    }

    let rows = packages
        .iter()
        .map(|package| PackageRow {
            name: package.name.clone(),
            version: package.version.clone(),
            manager: package.manager.clone(),
            arch: package.arch.clone().unwrap_or_else(|| "-".to_string()),
            description: package
                .description
                .clone()
                .unwrap_or_else(|| "-".to_string()),
        })
        .collect::<Vec<_>>();

    let table = Table::new(rows).with(Style::rounded()).to_string();
    println!("{table}");
}

pub fn print_packages_json(packages: &[Package]) -> Result<()> {
    print_json(packages)
}

pub fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
}

fn print_json<T>(value: &T) -> Result<()>
where
    T: Serialize + ?Sized,
{
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}
