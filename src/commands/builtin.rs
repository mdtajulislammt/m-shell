use std::process::Command;
use crate::parser;

pub fn execute(command: &parser::Command) {
    match Command::new(&command.name).args(&command.args).spawn() {
        Ok(mut child) => {
            child.wait().unwrap();
        }
        Err(e) => eprintln!("Command not found: {}", e),
    }
}
