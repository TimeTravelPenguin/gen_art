use clap::{Parser, Subcommand, ValueEnum};
use strum::{EnumString, VariantNames};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Run a project.
    #[command(arg_required_else_help = true)]
    Run { project: Project },
    /// List available projects.
    List,
}

#[derive(Debug, EnumString, VariantNames, ValueEnum, Copy, Clone, PartialEq, Eq)]
pub enum Project {
    /// A simple demo of a grid and crosshair, showing the window coordinates.
    Coord,
    /// Generates a random dungeon using the Binary Space Partitioning (BSP) algorithm and visualizes it.
    Dungeon,
}
