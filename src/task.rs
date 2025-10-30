pub struct Task {
    pub description: String,
    pub done: bool,
}

pub fn add_task(list: &mut Vec<Task>, description: String) {
    list.push(Task {
        description,
        done: false,
    });
    println!("Tugas baru ditambahkan!");
}

pub fn list_tasks(list: &Vec<Task>) {
    if list.is_empty() {
        println!("(Belum ada tugas)");
        return;
    }

    println!("Daftar Tugas: ");
    for (i, task) in list.iter().enumerate() {
        let done = if task.done { "X" } else { " " };
        println!("{}. [{}] {}", i + 1, done, task.description);
    }
}

pub fn mark_done(list: &mut Vec<Task>, id: usize) {
    if id == 0 || id > list.len() {
        println!("Error: Nomor tugas {} tidak valid!", id);
        return;
    }
    let index = id - 1;
    list[index].done = true;
    println!("Tugas {} telah ditandai selesai.", id);
}

pub fn remove_task(list: &mut Vec<Task>, id: usize) {
    if id == 0 || id > list.len() {
        println!("Error: Nomor tugas {} tidak valid!", id);
        return;
    }

    let index = id - 1;
    if let Some(_) = list.get(index) {
        list.remove(index);
        println!("Todo {} berhasil dihapus", id);
    } else {
        println!("Todo {} tidak ditemukan!", id);
    }
}