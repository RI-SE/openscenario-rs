//! Analysis of an OpenSCENARIO document: entities, storyboard, parameters, catalogs,
//! expressions and parameter variations, as data. The storyboard part also describes the
//! init, each act with its triggers, the execution flow and a timeline of the acts.
//!
//! [`analyze`] and [`analyze_file`] return a [`ScenarioAnalysis`]. [`format_text`] writes it
//! as a text report. The result types derive `Serialize` and `Deserialize`, so a caller can
//! send the result as JSON.
//!
//! **The result types are unstable until 1.0.** A minor release can add a field or a type.
//! Each type is `#[non_exhaustive]` for this reason.
//!
//! A part of the document that the analysis cannot resolve is a value in the result, not an
//! error. Examples: a catalog entry that is not found gives a
//! [`CatalogResolutionDetail`] with `success: false` and an `error_message`, and an expression
//! that does not evaluate increments `expressions_failed`.
//!
//! ```rust,no_run
//! use openscenario_rs::analysis::{analyze_file, format_text};
//! use std::path::Path;
//!
//! let analysis = analyze_file(Path::new("scenario.xosc"))?;
//! println!("{}", format_text(&analysis));
//! # Ok::<(), openscenario_rs::Error>(())
//! ```

use crate::types::scenario::storyboard::{OpenScenario, OpenScenarioDocumentType};
use std::path::Path;

mod analyzer;
mod catalogs;
mod expressions;
mod formatter;
mod maneuvers;
mod storyboard;
mod types;
mod variations;

pub use formatter::format_text;
pub use types::*;

/// Read and parse the file at `path`, and analyze it.
///
/// A relative path in the document (a catalog directory, the scenario file of a parameter
/// variation) starts at the directory of `path`.
///
/// # Errors
///
/// Returns an error only if the file does not read or does not parse.
pub fn analyze_file(path: &Path) -> crate::Result<ScenarioAnalysis> {
    let document = crate::parse_from_file(path)?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new(""));
    Ok(analyze(&document, base_dir))
}

/// Analyze a parsed document.
///
/// `base_dir` is the directory where a relative path in the document starts. For a
/// document read from a file, use the directory of the file.
pub fn analyze(document: &OpenScenario, base_dir: &Path) -> ScenarioAnalysis {
    let document_kind = document.document_type();
    let is_scenario = document_kind == OpenScenarioDocumentType::Scenario;
    let header = &document.file_header;

    let header_info = HeaderInfo {
        description: analyzer::text_or(&header.description, "N/A"),
        author: analyzer::text_or(&header.author, "N/A"),
        date: analyzer::text_or(&header.date, "N/A"),
        rev_major: header.rev_major.as_literal().copied().unwrap_or(0),
        rev_minor: header.rev_minor.as_literal().copied().unwrap_or(0),
    };

    let entity_summary = analyzer::analyze_entities(document);
    let parameter_info = analyzer::analyze_parameters(document);
    let catalog_info = analyzer::analyze_catalogs(document);

    let parameters = expressions::global_parameters(document);
    let stories = document
        .storyboard
        .as_ref()
        .filter(|_| is_scenario)
        .map_or(&[][..], |storyboard| storyboard.stories.as_slice());
    let maneuvers = maneuvers::ResolvedManeuvers::resolve(
        stories,
        document.catalog_locations.as_ref(),
        &parameters,
        base_dir,
    );
    let storyboard_summary =
        is_scenario.then(|| analyzer::analyze_storyboard(document, &maneuvers));
    let expression_analysis =
        is_scenario.then(|| expressions::resolve_expressions_in_scenario(document, &parameters));
    let catalog_resolution = (is_scenario
        && (catalog_info.has_catalog_locations || !maneuvers.details.is_empty()))
    .then(|| {
        let mut resolution = catalogs::resolve_catalog_references(document, &parameters, base_dir);
        for detail in maneuvers.details {
            catalogs::record(&mut resolution, detail);
        }
        resolution
    });
    let parameter_variation_analysis = document
        .parameter_value_distribution
        .as_ref()
        .filter(|_| document_kind == OpenScenarioDocumentType::ParameterVariation)
        .map(|distribution| variations::analyze_parameter_variation(distribution, base_dir));

    ScenarioAnalysis {
        document_type: format!("{:?}", document_kind),
        header_info,
        entity_summary,
        storyboard_summary,
        parameter_info,
        catalog_info,
        expression_analysis,
        catalog_resolution,
        parameter_variation_analysis,
    }
}
