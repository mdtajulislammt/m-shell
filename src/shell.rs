use std::process::Command;
use crate::parser;
use crate::commands;
use rustyline::error::ReadlineError;

pub fn run_shell_loop() {
    let mut rl = rustyline::DefaultEditor::new().expect("Failed to init Editor");

    loop {
        let cwd = std::env::current_dir().unwrap();
        let prompt = format!("m-shell:{} $ ", cwd.display());
        
        match rl.readline(&prompt) {
            Ok(line) => {
                if line.trim().is_empty() { continue; }
                rl.add_history_entry(line.as_str()).ok();

                let input = parser::parse_input(&line);

                if commands::handle_builtin(&input.command, &input.args) {
                    continue;
                }

                execute_external(input.command, input.args);
            },
            Err(ReadlineError::Interrupted) => continue, // Ctrl-C
            Err(ReadlineError::Eof) => break,           // Ctrl-D
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }
}

fn execute_external(cmd: String, args: Vec<String>) {
    let output = Command::new(cmd).args(args).spawn();

    match output {
        Ok(mut child) => {
            child.wait().expect("Command failed to finish");
        },
        Err(e) => eprintln!("m-shell: command not found: {}", e),
    }
}