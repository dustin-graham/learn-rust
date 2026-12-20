# Lesson 9 — Command-line interfaces with `clap`

**What you will learn**

- How to declare a CLI with `clap`'s derive API: `Parser`, `Subcommand`, `Args`, `ValueEnum`.
- How doc comments become `--help` text, and how defaults and custom types work.
- How to test argument parsing without running a process.
- How to structure a CLI binary: thin `main`, typed errors, exit codes, stdout vs stderr.

## Why `clap`

`std::env::args()` gives you a list of strings. Everything else (flags,
subcommands, help, errors, shell completion) you would write by hand. `clap`
is the standard crate for this. Its derive API turns a struct into a parser,
and the struct *is* the documentation.

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

## A first parser

```rust
use clap::Parser;

/// Estimate a one-rep max from a set.
#[derive(Debug, Parser)]
#[command(name = "e1rm", version)]
struct Cli {
    /// Weight lifted, in kilograms.
    weight: f64,

    /// Repetitions performed.
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    reps: u32,

    /// Print the formula as well.
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let cli = Cli::parse_from(["e1rm", "100", "--reps", "5", "-v"]);
    // Epley. A single rep is already a true 1RM, so it is returned as is.
    let e1rm = if cli.reps == 1 {
        cli.weight
    } else {
        cli.weight * (1.0 + f64::from(cli.reps) / 30.0)
    };
    if cli.verbose {
        println!("Epley: w * (1 + r / 30) for r >= 2; w for r == 1");
    }
    println!("{e1rm:.1} kg"); // 116.7 kg
}
```

In a real program you call `Cli::parse()`, which reads `std::env::args()`.
The example uses `parse_from` so it runs anywhere.

What the derive does:

- A field without `#[arg(short/long)]` is a **positional** argument.
- `bool` fields are flags. `Option<T>` fields are optional. `Vec<T>` fields
  accept many values.
- Any field type that implements `FromStr` (or `clap::ValueEnum`) is parsed
  for you. The type must also be `Clone + Send + Sync + 'static`. A parse
  failure prints a clear error and exits with code 2.
- `value_parser!(u32).range(1..)` adds a range check, so `--reps 0` is
  rejected before your code runs.
- `///` doc comments become help text. The comment on the struct is the
  program description. `#[command(version)]` adds `--version`, using the
  version from `Cargo.toml`.

`e1rm --help` prints:

```text
Estimate a one-rep max from a set

Usage: e1rm [OPTIONS] <WEIGHT>

Arguments:
  <WEIGHT>  Weight lifted, in kilograms

Options:
  -r, --reps <REPS>  Repetitions performed [default: 1]
  -v, --verbose      Print the formula as well
  -h, --help         Print help
  -V, --version      Print version
```

> **Coming from Kotlin/Java:** this is like `kotlinx-cli`, picocli, or
> Swift's `ArgumentParser`, which was inspired by `clap`. The types do the
> validation; you never touch raw strings.

## Subcommands

Real tools have verbs: `git commit`, `cargo test`. Model them as an enum that
derives `Subcommand`. Each variant is a subcommand; its fields are the
subcommand's arguments. A variant can also wrap a struct that derives `Args`
(`Records(RecordsArgs)` below). To share a group of options between several
commands, put them in an `Args` struct and add it to each with
`#[command(flatten)]`.

```rust
use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "liftlog", about = "Plan workouts and log results")]
struct Cli {
    /// Where to keep the event log.
    #[arg(long, global = true, default_value = ".liftlog/events.jsonl")]
    data: std::path::PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Manage the exercise catalog.
    #[command(subcommand)]
    Exercise(ExerciseCommand),
    /// Show personal records.
    Records(RecordsArgs),
}

#[derive(Debug, Subcommand)]
enum ExerciseCommand {
    /// Add an exercise to the catalog.
    Create {
        name: String,
        #[arg(long, value_enum, default_value_t = Category::Strength)]
        category: Category,
    },
    /// List all exercises.
    List,
}

#[derive(Debug, Args)]
struct RecordsArgs {
    /// Only show this exercise.
    #[arg(long)]
    exercise: Option<String>,
    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Table)]
    format: Format,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Category {
    Strength,
    Cardio,
    Mobility,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Table,
    Json,
}

fn main() {
    let cli = Cli::parse_from(["liftlog", "exercise", "create", "Back Squat", "--category", "strength"]);
    match cli.command {
        Command::Exercise(ExerciseCommand::Create { name, category }) => {
            println!("create {name} ({category:?}) in {}", cli.data.display());
        }
        Command::Exercise(ExerciseCommand::List) => println!("list"),
        Command::Records(args) => println!("records {:?} as {:?}", args.exercise, args.format),
    }
}
```

`ValueEnum` turns `Strength` into the accepted value `strength`, and lists
the choices in `--help`. `global = true` lets `--data` appear before or after
the subcommand.

## Custom value types

`clap` parses any `FromStr` type, so your domain newtypes work directly. The
error message from `FromStr` appears in the CLI error.

```rust
use clap::Parser;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
struct Kilograms(f64);

impl FromStr for Kilograms {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let v: f64 = s.trim_end_matches("kg").parse().map_err(|_| format!("not a weight: {s}"))?;
        if v <= 0.0 {
            return Err("weight must be positive".into());
        }
        Ok(Kilograms(v))
    }
}

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long)]
    weight: Kilograms,
}

fn main() {
    let ok = Cli::try_parse_from(["log", "--weight", "120kg"]).unwrap();
    println!("{} kg", ok.weight.0);
    let bad = Cli::try_parse_from(["log", "--weight", "0kg"]).unwrap_err();
    println!("{bad}");
    // error: invalid value '0kg' for '--weight <WEIGHT>': weight must be positive
}
```

## Testing the parser

Two cheap tests catch most CLI bugs:

```rust
use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long)]
    reps: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory; // provides Cli::command()

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert(); // checks for conflicting names, bad defaults, ...
    }

    #[test]
    fn parses_reps() {
        let cli = Cli::try_parse_from(["t", "--reps", "5"]).unwrap();
        assert_eq!(cli.reps, 5);
        assert!(Cli::try_parse_from(["t", "--reps", "five"]).is_err());
    }
}

fn main() {
    println!("{:?}", Cli::parse_from(["t", "--reps", "3"]));
}
```

Use `try_parse_from` in tests: it returns a `Result` instead of exiting.

## Structuring the binary

Keep `main` small. Parse, build dependencies, dispatch, and map errors to an
exit code. Put the logic in functions (or a library crate) you can test.

```rust
use std::process::ExitCode;

#[derive(Debug)]
enum AppError {
    NotFound(String),
    Conflict(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::NotFound(what) => write!(f, "not found: {what}"),
            AppError::Conflict(what) => write!(f, "conflict: {what}"),
        }
    }
}

impl std::error::Error for AppError {}

fn run(args: &[&str]) -> Result<String, AppError> {
    match args {
        ["show", id] => Err(AppError::NotFound(format!("plan {id}"))),
        ["publish", id] => Err(AppError::Conflict(format!("plan {id} changed; retry"))),
        _ => Ok("ok".into()),
    }
}

fn main() -> ExitCode {
    match run(&["show", "42"]) {
        Ok(output) => {
            println!("{output}"); // results go to stdout
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}"); // diagnostics go to stderr
            ExitCode::FAILURE
        }
    }
}
```

> **Idiom:** in an application binary, `anyhow::Result<()>` as the return
> type of `main` is common and fine. Libraries return typed errors (week 2).
> The capstone CLI may use `anyhow` in `main` and typed errors everywhere else.

> **Pitfall:** do not let `clap` types leak into your domain. Convert
> `ExerciseCommand::Create { .. }` into the domain's `CreateExercise` command
> in the CLI crate. The domain should not depend on `clap`.

## Further reading

- [clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html)
- [clap derive reference](https://docs.rs/clap/latest/clap/_derive/index.html)
- [Command Line Applications in Rust (book)](https://rust-cli.github.io/book/)

## Key points

- Derive `Parser` on a struct; fields are arguments, doc comments are help text.
- Subcommands are an enum deriving `Subcommand`; shared options are a struct deriving `Args`.
- Any `FromStr` type is a valid argument type, so domain newtypes validate input for free.
- Test with `try_parse_from` and `Cli::command().debug_assert()`.
- Keep `main` thin: parse, dispatch, print results to stdout and errors to stderr, return an `ExitCode`.
