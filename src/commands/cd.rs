use std::env;
use std::path::Path;

pub fn execute(args: &[String]) {
    if args.is_empty() {
        if let Some(home) = dirs::home_dir() {
            if let Err(e) = env::set_current_dir(&home) {
                eprintln!("cd: {}", e);
            }
        }
    } else {
        let path = Path::new(&args[0]);
        if let Err(e) = env::set_current_dir(path) {
            eprintln!("cd: {}", e);
        }
    }
}
