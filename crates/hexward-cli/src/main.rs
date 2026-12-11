//! The `hexward` binary.
//!
//! Subcommands are added by the tasks that implement them (`specs/tasks.md`); until then the
//! binary only reports its version and usage.

use clap::Parser;

/// Command-line arguments for `hexward`.
#[derive(Debug, Parser)]
#[command(name = "hexward", version, arg_required_else_help = true)]
struct Cli {}

fn main() {
    let Cli {} = Cli::parse();
}
