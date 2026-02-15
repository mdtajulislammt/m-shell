use std::env;
use std::path::Path;

pub fn execute_cd(args: &[String]) {
    let new_dir = args.get(0).map(|s| s.as_str()).unwrap_or("/");
    let root = Path::new(new_dir);
    
    if let Err(e) = env::set_current_dir(&root) {
        eprintln!("m-shell: cd: {}: {}", new_dir, e);
    }
}