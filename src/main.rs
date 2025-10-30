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
use mytodo_cli::{Cli, run};
use clap::Parser;

fn main() -> anyhow::Result<()>{
    let cli = Cli::parse();

    run(cli)?;

    Ok(())
}
