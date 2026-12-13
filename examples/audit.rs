//! Audits a dataset and prints the JSON report (exit 1 on any problem). Usage:
//! `cargo run --example audit [-- path/to/dataset.json | path/to/data]` (default: the bundled
//! tables). A directory is read like `data/`: `catalog.json` and
//! `<version>/<launcher>/<loader>/mappings.json`.

use mc_mappings::Dataset;
use std::path::Path;
use std::process::ExitCode;

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Subdirectory names of `dir`, sorted.
fn names(dir: &Path) -> Result<Vec<String>, String> {
    let mut names = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    names.sort();
    Ok(names)
}

fn load_dir(dir: &Path) -> Result<Dataset, String> {
    let mut tables = Vec::new();
    for version in names(dir)? {
        for launcher in names(&dir.join(&version))? {
            for loader in names(&dir.join(&version).join(&launcher))? {
                let json = read(
                    &dir.join(&version)
                        .join(&launcher)
                        .join(&loader)
                        .join("mappings.json"),
                )?;
                tables.push((version.clone(), launcher.clone(), loader, json));
            }
        }
    }
    Dataset::from_parts(
        &read(&dir.join("catalog.json"))?,
        tables
            .iter()
            .map(|(v, l, o, j)| (v.as_str(), l.as_str(), o.as_str(), j.as_str())),
    )
    .map_err(|e| format!("{}: {e}", dir.display()))
}

fn main() -> ExitCode {
    let dataset = match std::env::args().nth(1) {
        Some(path) if Path::new(&path).is_dir() => load_dir(Path::new(&path)),
        Some(path) => read(Path::new(&path))
            .and_then(|text| Dataset::from_json(&text).map_err(|e| format!("{path}: {e}"))),
        None => Dataset::minecraft_v1().map_err(|e| e.to_string()),
    };
    match dataset {
        Err(e) => {
            eprintln!("invalid dataset: {e}");
            ExitCode::FAILURE
        }
        Ok(dataset) => {
            let report = dataset.audit();
            println!(
                "{}",
                serde_json::to_string_pretty(&report).expect("serializable report")
            );
            if report.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
