use clap::Parser;
use nannou::prelude::*;
use strum::VariantNames;

use crate::{
    app::{GenericProject, Project, ProjectModel},
    projects::GridModel,
};

mod app;
mod cli;
mod projects;

fn main() {
    let app = cli::Cli::parse();

    match app.command {
        cli::Commands::Run { project } => match project {
            cli::Project::GridDemo => run_project::<GridModel>(),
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

fn run_project<M: ProjectModel + 'static>() {
    GenericProject::<M>::run()
}

