//! Command-line tools for OpenSCENARIO files: `inspect` and `validate`.
//!
//! Exit codes of `validate`: 0 = no error finding, 1 = one or more error findings,
//! 2 = the tool failed (a file is missing or not readable, the schema does not load).
//! Exit codes of `inspect`: 0 = done, 2 = the file is missing or does not parse.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use openscenario_rs::analysis;
use openscenario_rs::validation::{Finding, Severity, ValidationReport, XsdValidator};
use serde_json::json;

#[derive(Parser)]
#[command(
    name = "openscenario-cli",
    version,
    about = "Inspect and validate OpenSCENARIO files"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Describe a scenario: entities, storyboard, parameters, catalogs
    Inspect {
        /// The OpenSCENARIO file
        file: PathBuf,
        /// Output format
        #[arg(short, long, value_enum, default_value_t = InspectFormat::Text)]
        format: InspectFormat,
        /// Print only the summary line (text format)
        #[arg(short, long)]
        quiet: bool,
    },
    /// Check files against the schema and the semantic rules
    Validate {
        /// The OpenSCENARIO files, or folders with --recursive
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Find .xosc files in folders
        #[arg(short, long)]
        recursive: bool,
        /// Output format
        #[arg(short, long, value_enum, default_value_t = ValidateFormat::Human)]
        format: ValidateFormat,
        /// An XSD schema file. The default is the schema that is built into the library
        #[arg(short, long)]
        schema: Option<PathBuf>,
        /// Print only the summary line (human format)
        #[arg(short, long)]
        quiet: bool,
    },
}

#[derive(ValueEnum, Clone, Copy)]
enum InspectFormat {
    Text,
    Json,
}

#[derive(ValueEnum, Clone, Copy)]
enum ValidateFormat {
    Human,
    Json,
}

/// A failure of the tool itself (exit code 2).
type ToolError = Box<dyn std::error::Error>;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Inspect {
            file,
            format,
            quiet,
        } => inspect(&file, format, quiet),
        Command::Validate {
            files,
            recursive,
            format,
            schema,
            quiet,
        } => validate(&files, recursive, format, schema.as_deref(), quiet),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::from(2)
        }
    }
}

fn inspect(file: &Path, format: InspectFormat, quiet: bool) -> Result<u8, ToolError> {
    let analysis = analysis::analyze_file(file)?;
    match format {
        InspectFormat::Json => println!("{}", serde_json::to_string_pretty(&analysis)?),
        InspectFormat::Text if quiet => println!(
            "{}: {}, {} entities",
            file.display(),
            analysis.document_type,
            analysis.entity_summary.total_entities
        ),
        InspectFormat::Text => print!("{}", analysis::format_text(&analysis)),
    }
    Ok(0)
}

struct FileReport {
    path: PathBuf,
    report: ValidationReport,
}

fn validate(
    paths: &[PathBuf],
    recursive: bool,
    format: ValidateFormat,
    schema: Option<&Path>,
    quiet: bool,
) -> Result<u8, ToolError> {
    // Parse the schema once for all files.
    let mut validator = match schema {
        Some(path) => XsdValidator::from_schema_file(path)?,
        None => XsdValidator::embedded()?,
    };

    let files = collect_files(paths, recursive)?;
    if files.is_empty() {
        return Err("no .xosc files found to validate".into());
    }

    let mut reports = Vec::new();
    for path in files {
        let xml = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let report = validator.validate_xml(&xml)?;
        reports.push(FileReport { path, report });
    }

    match format {
        ValidateFormat::Human => print!("{}", format_human(&reports, quiet)),
        ValidateFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&format_json(&reports))?)
        }
    }
    Ok(u8::from(reports.iter().any(|r| r.report.has_errors())))
}

/// Explicit files are always validated. Folders (with `recursive`) give their `.xosc` files.
fn collect_files(paths: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>, ToolError> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            if !recursive {
                return Err(format!(
                    "{} is a directory; use --recursive to validate the files in it",
                    path.display()
                )
                .into());
            }
            collect_files_from_dir(path, &mut files)?;
        } else if path.is_file() {
            files.push(path.clone());
        } else {
            return Err(format!("file not found: {}", path.display()).into());
        }
    }
    Ok(files)
}

fn collect_files_from_dir(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), ToolError> {
    let mut entries = fs::read_dir(dir)
        .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_files_from_dir(&path, files)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("xosc") {
            files.push(path);
        }
    }
    Ok(())
}

fn count(findings: &[Finding], severity: Severity) -> usize {
    findings.iter().filter(|f| f.severity == severity).count()
}

fn format_human(reports: &[FileReport], quiet: bool) -> String {
    let mut out = String::new();
    if !quiet {
        for FileReport { path, report } in reports {
            let errors = count(&report.findings, Severity::Error);
            let mark = if errors == 0 { "ok  " } else { "FAIL" };
            out.push_str(&format!("{mark} {}\n", path.display()));
            for finding in &report.findings {
                let severity = match finding.severity {
                    Severity::Error => "error",
                    _ => "warning",
                };
                let place = match (finding.line, finding.column, &finding.location) {
                    (Some(line), Some(column), _) => format!("{line}:{column}"),
                    (Some(line), None, _) => line.to_string(),
                    (None, _, Some(location)) => location.clone(),
                    _ => "-".to_string(),
                };
                out.push_str(&format!(
                    "  {severity} [{}] {place}: {}\n",
                    finding.category, finding.message
                ));
                if let Some(suggestion) = &finding.suggestion {
                    out.push_str(&format!("    suggestion: {suggestion}\n"));
                }
            }
        }
    }
    let valid = reports.iter().filter(|r| !r.report.has_errors()).count();
    let errors: usize = reports
        .iter()
        .map(|r| count(&r.report.findings, Severity::Error))
        .sum();
    let warnings: usize = reports
        .iter()
        .map(|r| count(&r.report.findings, Severity::Warning))
        .sum();
    out.push_str(&format!(
        "Summary: {valid}/{} files valid, {errors} errors, {warnings} warnings\n",
        reports.len()
    ));
    out
}

fn format_json(reports: &[FileReport]) -> serde_json::Value {
    let valid = reports.iter().filter(|r| !r.report.has_errors()).count();
    json!({
        "summary": {
            "total": reports.len(),
            "valid": valid,
            "invalid": reports.len() - valid,
        },
        "files": reports.iter().map(|r| json!({
            "path": r.path.display().to_string(),
            "valid": !r.report.has_errors(),
            "findings": r.report.findings,
        })).collect::<Vec<_>>(),
    })
}
