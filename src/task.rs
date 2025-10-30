use std::path::Path;
use serde::{Deserialize, Serialize};
use anyhow::{bail, Result};
use std::fs;
#[derive(Serialize, Deserialize)]
pub struct Task {
    pub description: String,
    pub done: bool,
}
#[derive(Serialize, Deserialize, Default)]
pub struct TaskList {
    pub tasks: Vec<Task>,
}

impl TaskList {
    const FILE_PATH: &'static str = "tasks.json";
    pub fn load() -> Result<Self> {
        if !Path::new(Self::FILE_PATH).exists() {
            return Ok(Self::default());
        }

        let data = fs::read_to_string(Self::FILE_PATH)?;
        let list = serde_json::from_str::<TaskList>(&data)?;

        Ok(list)
    }

    pub fn save(&self) -> Result<()> {
        let data = serde_json::to_string_pretty(self)?;
        fs::write(Self::FILE_PATH, data)?;
        Ok(())
    }

    pub fn add(&mut self, desc: String) {
        self.tasks.push(Task { description: desc, done: false });
        println!("Tugas baru ditambahkan {}", self.tasks.len() - 1);
    }

    pub fn print(&self) {
        if self.tasks.is_empty() {
            println!("(Belum ada tugas)");
            return
        }

        println!("Daftar Tugas:");
        for (i, task) in self.tasks.iter().enumerate() {
            let done = if task.done { "X" } else { " " };
            println!("{}. [{}] {}", i + 1, done, task.description);
        }
    }

    pub fn done(&mut self, id: usize) -> Result<()> {
        if id == 0 || id > self.tasks.len() {
            bail!("Nomor tugas {} tidak valid!", id);
        }
        let index = id - 1;
        self.tasks[index].done = true;
        println!("Tugas {} telah ditandai selesai.", id);
        Ok(())
    }

    pub fn remove(&mut self, id: usize) -> Result<()> {
        if id == 0 || id > self.tasks.len() {
            bail!("Nomor tugas {} tidak valid!", id);
        }

        let index = id - 1;
        let _ = self.tasks.remove(index);
        println!("Tugas {} berhasil dihapus", id);
        Ok(())
    }
}
