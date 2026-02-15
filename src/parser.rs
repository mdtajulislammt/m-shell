pub struct Command {
    pub name: String,
    pub args: Vec<String>,
}

pub fn parse(input: &str) -> Command {
    let parts: Vec<&str> = input.trim().split_whitespace().collect();
    if parts.is_empty() {
        return Command {
            name: String::new(),
            args: Vec::new(),
        };
    }

    let name = parts[0].to_string();
    let args = parts[1..].iter().map(|s| s.to_string()).collect();

    Command { name, args }
}
