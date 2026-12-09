//! The parameter-variation section: the referenced scenario and the distributions.

use super::analyzer::text_or;
use super::types::*;
use crate::types::distributions::{
    Deterministic, DeterministicSingleParameterDistributionType, DistributionDefinition,
    ParameterValueDistribution,
};
use std::path::Path;

/// The number of values in `sample_values`.
const SAMPLE_VALUES: usize = 3;

/// Analyze the `ParameterValueDistribution` of a parameter-variation document.
///
/// The path of the scenario file starts at `base_dir`. If it does not load, the result says
/// so in `referenced_scenario.error_message`.
pub(super) fn analyze_parameter_variation(
    distribution: &ParameterValueDistribution,
    base_dir: &Path,
) -> ParameterVariationInfo {
    let filepath = distribution.scenario_file.filepath.clone();
    let mut referenced = ReferencedScenarioInfo {
        filepath: filepath.clone(),
        resolved_path: "Unknown".to_string(),
        loaded_successfully: false,
        description: "N/A".to_string(),
        author: "N/A".to_string(),
        entities_count: 0,
        template_parameters: Vec::new(),
        error_message: None,
    };

    let path = base_dir.join(&filepath);
    if path.exists() {
        referenced.resolved_path = path.display().to_string();
        match crate::parse_from_file(&path) {
            Ok(template) => {
                referenced.loaded_successfully = true;
                referenced.description = text_or(&template.file_header.description, "N/A");
                referenced.author = text_or(&template.file_header.author, "N/A");
                referenced.entities_count = template
                    .entities
                    .as_ref()
                    .map_or(0, |e| e.scenario_objects.len());
                if let Some(params) = &template.parameter_declarations {
                    referenced.template_parameters = params
                        .parameter_declarations
                        .iter()
                        .map(|p| text_or(&p.name, "Unknown"))
                        .collect();
                }
            }
            Err(e) => referenced.error_message = Some(format!("Failed to load: {}", e)),
        }
    } else {
        referenced.error_message = Some(format!(
            "Failed to resolve path: Referenced scenario file not found: {}",
            path.display()
        ));
    }

    let (deterministic_analysis, stochastic_analysis) = match &distribution.distribution {
        DistributionDefinition::Deterministic(d) => (Some(analyze_deterministic(d)), None),
        DistributionDefinition::Stochastic(s) => (
            None,
            Some(StochasticAnalysis {
                distributions_count: s.distributions.len(),
            }),
        ),
    };

    let total_parameters = deterministic_analysis
        .as_ref()
        .map_or(0, |d| d.single_distributions.len())
        + stochastic_analysis
            .as_ref()
            .map_or(0, |s| s.distributions_count);
    let estimated_combinations = deterministic_analysis
        .as_ref()
        .map_or(1, |d| d.total_combinations);

    ParameterVariationInfo {
        referenced_scenario: referenced,
        deterministic_analysis,
        stochastic_analysis,
        total_parameters,
        estimated_combinations,
    }
}

/// Describe each single-parameter distribution, and multiply their value counts.
fn analyze_deterministic(deterministic: &Deterministic) -> DeterministicAnalysis {
    let mut analysis = DeterministicAnalysis {
        single_distributions: Vec::new(),
        multi_distributions_count: deterministic.multi_distributions().count(),
        total_combinations: 1,
    };

    for single in deterministic.single_distributions() {
        let mut detail = DistributionDetail {
            parameter_name: text_or(&single.parameter_name, "Unknown"),
            distribution_type: "Unknown".to_string(),
            value_count: 0,
            sample_values: Vec::new(),
            range_info: None,
        };

        match &single.distribution {
            DeterministicSingleParameterDistributionType::DistributionSet(set) => {
                detail.distribution_type = "ValueSet".to_string();
                detail.value_count = set.elements.len();
                detail.sample_values = set
                    .elements
                    .iter()
                    .take(SAMPLE_VALUES)
                    .map(|element| text_or(&element.value, "?"))
                    .collect();
                analysis.total_combinations = analysis
                    .total_combinations
                    .saturating_mul(set.elements.len().max(1));
            }
            DeterministicSingleParameterDistributionType::DistributionRange(range) => {
                detail.distribution_type = "Range".to_string();
                let lower = range.range.lower_limit.as_literal().copied();
                let upper = range.range.upper_limit.as_literal().copied();
                let step = range.step_width.as_literal().copied();
                let calculated_count = match (lower, upper, step) {
                    (Some(l), Some(u), Some(s)) => range_count(l, u, s),
                    _ => 1,
                };
                let text = |v: Option<f64>| v.map_or_else(|| "?".to_string(), |v| v.to_string());
                detail.value_count = calculated_count;
                detail.range_info = Some(RangeInfo {
                    lower_limit: text(lower),
                    upper_limit: text(upper),
                    step_width: text(step),
                    calculated_count,
                });
                analysis.total_combinations =
                    analysis.total_combinations.saturating_mul(calculated_count);
            }
            DeterministicSingleParameterDistributionType::UserDefinedDistribution(_) => {
                detail.distribution_type = "UserDefined".to_string();
            }
        }

        analysis.single_distributions.push(detail);
    }

    analysis
}

/// The number of values `lower + k * step` with `k >= 0` that are not above `upper`.
///
/// A step that is not positive, or a range with `upper < lower`, gives one value. The small
/// tolerance keeps a value that is on `upper` when the division is not exact in binary.
fn range_count(lower: f64, upper: f64, step: f64) -> usize {
    if step <= 0.0 || upper < lower {
        return 1;
    }
    (((upper - lower) / step + 1e-9).floor() as usize).saturating_add(1)
}
