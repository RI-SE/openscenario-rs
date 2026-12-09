//! The expression section, and the global parameter values that the other sections use.

use super::types::*;
use crate::expression::evaluate_expression;
use crate::types::basic::Value;
use crate::types::scenario::storyboard::OpenScenario;
use std::collections::HashMap;

/// The maximum number of examples in `resolution_examples`.
const MAX_EXAMPLES: usize = 5;

/// The values of the global parameter declarations, by name.
///
/// This function reads the declarations in document order. It resolves a value that refers
/// to an earlier declaration (`$a` or `${$a * 2}`). It leaves out a declaration whose name or
/// value does not resolve.
pub(super) fn global_parameters(document: &OpenScenario) -> HashMap<String, String> {
    let mut parameters = HashMap::new();
    if let Some(declarations) = &document.parameter_declarations {
        for declaration in &declarations.parameter_declarations {
            if let (Ok(name), Ok(value)) = (
                declaration.name.resolve(&parameters),
                declaration.value.resolve(&parameters),
            ) {
                parameters.insert(name, value);
            }
        }
    }
    parameters
}

/// Evaluate `value` if it is an expression, and record the result in `result`.
fn resolve_string_value(
    value: &Value<String>,
    location: &str,
    result: &mut ExpressionAnalysisInfo,
    parameters: &HashMap<String, String>,
) {
    let Some(expr) = value.as_expression() else {
        return;
    };
    result.expressions_found += 1;
    match evaluate_expression::<String>(expr, parameters) {
        Ok(resolved) => {
            result.expressions_resolved += 1;
            if result.resolution_examples.len() < MAX_EXAMPLES {
                result
                    .resolution_examples
                    .push(ExpressionResolutionExample {
                        original: value.to_string(),
                        resolved,
                        location: location.to_string(),
                    });
            }
        }
        Err(_) => result.expressions_failed += 1,
    }
}

/// Evaluate the expressions in the names of the entities and of their catalog references.
///
/// This is the set of attributes that Munin's analyzer reads. It is not every expression in
/// the document.
pub(super) fn resolve_expressions_in_scenario(
    document: &OpenScenario,
    parameters: &HashMap<String, String>,
) -> ExpressionAnalysisInfo {
    let mut result = ExpressionAnalysisInfo {
        expressions_found: 0,
        expressions_resolved: 0,
        expressions_failed: 0,
        resolution_examples: Vec::new(),
    };

    let Some(entities) = &document.entities else {
        return result;
    };
    for entity in &entities.scenario_objects {
        resolve_string_value(&entity.name, "entity.name", &mut result, parameters);
        if let Some(vehicle) = entity.vehicle() {
            resolve_string_value(&vehicle.name, "vehicle.name", &mut result, parameters);
        }
        if let Some(pedestrian) = entity.pedestrian() {
            resolve_string_value(&pedestrian.name, "pedestrian.name", &mut result, parameters);
        }
        if let Some(catalog_ref) = entity.catalog_reference() {
            resolve_string_value(
                &catalog_ref.catalog_name,
                "catalog_reference.catalog_name",
                &mut result,
                parameters,
            );
            resolve_string_value(
                &catalog_ref.entry_name,
                "catalog_reference.entry_name",
                &mut result,
                parameters,
            );
        }
    }

    result
}
