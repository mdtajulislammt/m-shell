pub fn execute_help() {
    println!("--- M-Shell Help ---");
    println!("Built-in: cd, exit, help, clear");
    println!("External: Supports all OS commands like ls, git, npm, etc.");
}

pub fn execute_clear() {
    print!("{}[2J{}[1;1H", 27 as char, 27 as char);
}