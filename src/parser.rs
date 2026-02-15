pub struct CommandInput {
    pub command: String,
    pub args: Vec<String>,
}

pub fn parse_input(input: &str) -> CommandInput {
    let mut parts = input.trim().split_whitespace();
    let command = parts.next().unwrap_or("").to_string();
    let args = parts.map(|s| s.to_string()).collect();

    CommandInput { command, args }
}