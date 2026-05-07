use clap::{Args, Parser, Subcommand};

use crate::models::ManagerKind;

#[derive(Debug, Parser)]
#[command(
    name = "upkg",
    version,
    about = "Universal package inventory and inspection for UNIX-like systems",
    arg_required_else_help = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Detect the host system and installed package managers.
    Detect,
    /// List detected package managers.
    Managers,
    /// List installed packages across detected managers.
    List(ListArgs),
    /// Launch the interactive terminal dashboard.
    Tui,
}

#[derive(Debug, Args)]
pub struct ListArgs {
    /// Emit packages as JSON.
    #[arg(long)]
    pub json: bool,
    /// Restrict output to a single package manager.
    #[arg(long, value_enum)]
    pub manager: Option<ManagerKind>,
}
