mod cli; // declares cli.rs
mod collect_logs; // declares collect_logs.rs

fn main() -> std::io::Result<()> {
    cli::run()
}
