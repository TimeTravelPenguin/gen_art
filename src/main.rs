#![allow(dead_code)]

use clap::Parser;
use color_eyre::eyre::Result;
use strum::VariantNames;

use crate::{
    app::{GenericProject, Project},
    projects::{DungeonModel, GridModel},
};

mod app;
mod cli;
mod projects;

fn main() -> Result<()> {
    color_eyre::install()?;

    let app = cli::Cli::parse();

    match app.command {
        cli::Commands::Run { project } => match project {
            cli::Project::Coord => GenericProject::<GridModel>::run(),
            cli::Project::Dungeon => GenericProject::<DungeonModel>::run(),
        },
        cli::Commands::List => {
            println!("Available projects:");
            println!(
                "{}",
                cli::Project::VARIANTS
                    .iter()
                    .map(|p| format!("- {p}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
    }

    Ok(())
}
