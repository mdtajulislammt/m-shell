use std::io::{self, Write};
use crate::parser;
use crate::commands;

pub struct Shell {
    should_exit: bool,
}

impl Shell {
    pub fn new() -> Self {
        Shell { should_exit: false }
    }

    pub fn run(&mut self) {
        let stdin = io::stdin();
        let mut stdout = io::stdout();

        while !self.should_exit {
            print!("> ");
            stdout.flush().unwrap();

            let mut input = String::new();
            if stdin.read_line(&mut input).is_err() {
                break;
            }

            let input = input.trim();
            if input.is_empty() {
                continue;
            }

            let command = parser::parse(input);
            self.execute(command);
        }
    }

    fn execute(&mut self, command: parser::Command) {
        match command.name.as_str() {
            "exit" => self.should_exit = true,
            "cd" => commands::cd::execute(&command.args),
            _ => commands::builtin::execute(&command),
        }
    }
}
