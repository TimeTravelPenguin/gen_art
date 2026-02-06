#![allow(dead_code)]

use clap::Parser;
use strum::VariantNames;

use crate::{
    app::{GenericProject, Project},
    projects::GridModel,
};

mod app;
mod cli;
mod projects;

fn main() {
    let app = cli::Cli::parse();

    match app.command {
        cli::Commands::Run { project } => match project {
            cli::Project::GridDemo => GenericProject::<GridModel>::run(),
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
}
