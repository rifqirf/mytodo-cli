/*
 * My Todo List App CLI
 *
 * Fitur:
 * 1. Menambahkan todo
 * ex: mytodo add "Belajar Rust"
 * 2. Menampilkan todo list
 * ex: mytodo list
 * 3. menandai todo sebagai done
 * ex: mytodo done 2
 * 4. menghapus todo
 * ex: mytodo remove 2
 */
mod task;

use clap::{Parser, Subcommand};
use task::{Task, list_tasks, add_task, mark_done, remove_task};

#[derive(Parser)]
#[command(name = "mytodo", version = "0.1.0", about = "Aplikasi To-Do sederhana berbasis CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    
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

fn main() {
    let cli = Cli::parse();

    let mut tasks: Vec<Task> = Vec::new();

    match cli.command {
        Commands::Add { description } => {
            add_task(&mut tasks, description);
        },
        Commands::List => {
            list_tasks(&tasks);
        },
        Commands::Done { id } => {
            mark_done(&mut tasks, id);
        },
        Commands::Remove { id } => {
            remove_task(&mut tasks, id);
        },
    }
}
