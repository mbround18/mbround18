//! Generates the profile README from `crates/readme/profile.toml`.
//!
//! ```text
//! cargo run -p readme            # write README.md
//! cargo run -p readme -- --check # fail if README.md is stale (for CI)
//! cargo run -p readme -- --stdout
//! ```

mod config;
mod render;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;

use crate::config::Profile;

#[derive(Parser, Debug)]
#[command(about = "Generate the mbround18 profile README", version)]
struct Args {
    /// Profile definition to render.
    #[arg(long, default_value = "crates/readme/profile.toml")]
    config: PathBuf,

    /// Where the rendered README is written.
    #[arg(long, default_value = "README.md")]
    output: PathBuf,

    /// Verify the committed README matches the config instead of writing it.
    #[arg(long, conflicts_with = "stdout")]
    check: bool,

    /// Print to stdout instead of writing a file.
    #[arg(long)]
    stdout: bool,
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:?}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<ExitCode> {
    let root = workspace_root()?;
    let config_path = resolve(&root, &args.config);
    let output_path = resolve(&root, &args.output);

    let raw = fs::read_to_string(&config_path)
        .with_context(|| format!("reading {}", config_path.display()))?;
    let profile: Profile =
        toml::from_str(&raw).with_context(|| format!("parsing {}", config_path.display()))?;
    let rendered = render::render(&profile);

    if args.stdout {
        print!("{rendered}");
        return Ok(ExitCode::SUCCESS);
    }

    if args.check {
        let current = fs::read_to_string(&output_path).unwrap_or_default();
        if current == rendered {
            println!("{} is up to date", output_path.display());
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!(
            "{} is out of date — run `cargo run -p readme`",
            output_path.display()
        );
        return Ok(ExitCode::FAILURE);
    }

    fs::write(&output_path, &rendered)
        .with_context(|| format!("writing {}", output_path.display()))?;
    println!("wrote {} ({} bytes)", output_path.display(), rendered.len());
    Ok(ExitCode::SUCCESS)
}

/// Relative paths are anchored to the workspace root so the command works from
/// any directory.
fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn workspace_root() -> Result<PathBuf> {
    // CARGO_MANIFEST_DIR is crates/readme; the workspace root is two levels up.
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    match manifest.ancestors().nth(2) {
        Some(root) if root.join("Cargo.toml").is_file() => Ok(root.to_path_buf()),
        // Fall back to the current directory for a relocated binary.
        _ => std::env::current_dir().context("locating workspace root"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        let path = workspace_root().unwrap().join("crates/readme/profile.toml");
        toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn profile_toml_parses() {
        let profile = profile();
        assert!(!profile.identity.name.is_empty());
        assert!(!profile.sections.is_empty());
    }

    #[test]
    fn committed_readme_is_current() {
        let expected = render::render(&profile());
        let actual =
            fs::read_to_string(workspace_root().unwrap().join("README.md")).unwrap_or_default();
        assert_eq!(
            actual, expected,
            "README.md is stale — run `cargo run -p readme`"
        );
    }

    #[test]
    fn every_project_links_to_a_repo() {
        let profile = profile();
        let rendered = render::render(&profile);
        for section in &profile.sections {
            for project in &section.projects {
                let slug = project.slug(&profile.identity.github);
                assert!(
                    rendered.contains(&format!("https://github.com/{slug}")),
                    "{slug} missing from output"
                );
            }
        }
    }
}
