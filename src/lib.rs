mod task;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use task::{TaskList};

#[derive(Parser)]
#[command(name = "mytodo", version = "0.1.0", about = "Aplikasi To-Do sederhana berbasis CLI")]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {

    Add {
        description: String,
    },
    List,
    Done {
        id: usize,
    },
    Remove {
        id: usize,
    },
}

pub fn run(cli: Cli) -> Result<()> {
    let mut tasks= TaskList::load().unwrap_or_default();
    let mut updated = false;

    match cli.command {
        Commands::Add { description } => {
            let _ = tasks.add(description);
            updated = true;
        },
        Commands::List => {
            tasks.print();

        },
        Commands::Done { id } => {
            let _ = tasks.done(id);
            updated = true;
        },
        Commands::Remove { id } => {
            let _ = tasks.remove(id);
            updated = true;
        },
    }

    if updated {
        tasks.save().context("Gagal menyimpan data tugas")?;
    }

    Ok(())
}