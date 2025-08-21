use std::env;
use std::io;

// Import collect_logs from crate root
use crate::collect_logs::collect_logs;

const VERSION: &str = "0.1.0";

pub fn run() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        return run_pro(&args[1..]);
    }

    match args[1].as_str() {
        "help" | "--help" => print_help(),
        "version" | "--version" => println!("proxide v{}", VERSION),
        "collect-logs" => handle_collect_logs(&args[2..])?,
        _ => return run_pro(&args[1..]),
    }

    Ok(())
}

fn handle_collect_logs(args: &[String]) -> io::Result<()> {
    let mut output = String::from("./pro_logs.tar.gz");

    if !args.is_empty() {
        match args[0].as_str() {
            "--help" => {
                print_collect_logs_help();
                return Ok(());
            }
            "--output" => {
                if args.len() > 1 {
                    output = args[1].clone();
                } else {
                    eprintln!("proxide: --output requires a path");
                    return Ok(());
                }
            }
            _ => {}
        }
    }

    collect_logs(&output)
}

fn run_pro(args: &[String]) -> io::Result<()> {
    let status = std::process::Command::new("pro").args(args).status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

fn print_help() {
    println!("proxide v{} — The Pro Oxide Client", VERSION);
    println!();
    println!("Usage:");
    println!("  proxide [COMMAND] [ARGS...]");
    println!();
    println!("Commands:");
    println!("  help              Print this help message");
    println!("  version           Print version information");
    println!("  collect-logs      Collect logs and system info into a tarball");
}

fn print_collect_logs_help() {
    println!("Usage:");
    println!("  proxide collect-logs [--output FILE]");
    println!();
    println!("Collect logs and relevant system information into a tarball.");
    println!("This archive can be used later for troubleshooting or debugging.");
    println!();
    println!("Options:");
    println!("  --help            Show this help message and exit");
    println!("  --output FILE     Tarball where logs will be stored");
    println!("                    (Defaults to ./pro_logs.tar.gz)");
}
