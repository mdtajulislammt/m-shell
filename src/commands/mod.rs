pub mod cd;
pub mod builtin;

pub fn handle_builtin(cmd: &str, args: &[String]) -> bool {
    match cmd {
        "cd" => {
            cd::execute_cd(args);
            true
        },
        "help" => {
            builtin::execute_help();
            true
        },
        "clear" => {
            builtin::execute_clear();
            true
        },
        "exit" => {
            println!("Exiting M-Shell... Bye!");
            std::process::exit(0);
        },
        _ => false,
    }
}