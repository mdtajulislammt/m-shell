mod parser;
mod commands;
mod shell;

fn main() {
    println!("--- M-Shell Started ---");
    shell::run_shell_loop();
}