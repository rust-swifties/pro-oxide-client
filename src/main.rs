use std::env;
use std::process::{Command, exit};

fn main() {
    // Pass all arguments except our own binary name
    let args: Vec<String> = env::args().skip(1).collect();

    // Always try to run `pro`, even with no args
    let status = Command::new("pro")
        .args(&args)
        .status();

    match status {
        Ok(exit_status) => {
            match exit_status.code() {
                Some(code) => exit(code),
                None => {
                    // Process was killed by a signal (Unix)
                    exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("proxide: failed to execute `proxide`: {e}");
            exit(1);
        }
    }
}
