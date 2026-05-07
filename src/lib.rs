pub mod cli;
pub mod detect;
pub mod managers;
pub mod models;
pub mod output;
pub mod tui;
pub mod utils;

use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Commands};
use crate::managers::{collect_packages, instantiate_managers};

pub async fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Detect => {
            let system = detect::detect_system().await?;
            let managers = detect::detect_package_managers().await?;
            output::print_detect_report(&system, &managers);
        }
        Commands::Managers => {
            let managers = detect::detect_package_managers().await?;
            output::print_managers(&managers);
        }
        Commands::List(args) => {
            let detected = detect::detect_package_managers().await?;
            let managers = instantiate_managers(&detected);
            let inventory = collect_packages(&managers, args.manager).await;

            if args.json {
                output::print_packages_json(&inventory.packages)?;
            } else {
                output::print_packages_table(&inventory.packages);
            }

            output::print_warnings(&inventory.warnings);
        }
        Commands::Tui => {
            let system = detect::detect_system().await?;
            let managers = detect::detect_package_managers().await?;
            tui::run(system, managers).await?;
        }
    }

    Ok(())
}
