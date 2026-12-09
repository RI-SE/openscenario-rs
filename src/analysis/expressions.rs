//! The expression section, and the global parameter values that the other sections use.

use super::types::*;
use crate::expression::evaluate_expression;
use crate::types::basic::{OSString, Value};
use crate::types::scenario::storyboard::OpenScenario;
use crate::types::scope::ParameterScope;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde::de::IntoDeserializer;
use serde::Deserialize;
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

/// Evaluate every `${...}` expression in the attributes of the document.
///
/// The document is serialized with the crate serializer, and each attribute of each element is
/// read. An attribute is an expression when the typed deserializer reads it as one
/// ([`Value::as_expression`]); a `$name` reference is not an expression. Each expression is
/// evaluated with the parameters that are visible at its element (ASAM OpenSCENARIO XML 1.3,
/// section 9.1): the global declarations and the `ParameterDeclarations` of each enclosing
/// element. The `location` of an example is the element path and the attribute, for example
/// `/OpenSCENARIO/Storyboard/Story[@name='Main']/.../AbsoluteTargetSpeed/@value`.
///
/// `resolution_examples` holds at most [`MAX_EXAMPLES`] entries: the failures first, then the
/// successes, each in document order. For a failure, `resolved` is the error text.
///
/// If the document does not serialize, this function scans only the names that
/// [`scan_names`] reads, with `parameters`.
pub(super) fn resolve_expressions_in_scenario(
    document: &OpenScenario,
    parameters: &HashMap<String, String>,
) -> ExpressionAnalysisInfo {
    crate::serialize_str(document)
        .ok()
        .and_then(|xml| scan_xml(&xml))
        .unwrap_or_else(|| scan_names(document, parameters))
}

fn empty_info() -> ExpressionAnalysisInfo {
    ExpressionAnalysisInfo {
        expressions_found: 0,
        expressions_resolved: 0,
        expressions_failed: 0,
        resolution_examples: Vec::new(),
    }
}

/// One open element of the walk.
struct OpenElement {
    /// The path segment: the element name, with `[@name='...']` if it has a name.
    segment: String,
    /// The element name.
    name: String,
    /// True if the scope has a frame for the declarations of this element.
    has_frame: bool,
}

/// The expressions found by the walk, in document order.
struct Scan {
    failures: Vec<ExpressionResolutionExample>,
    successes: Vec<ExpressionResolutionExample>,
}

impl Scan {
    fn into_info(self) -> ExpressionAnalysisInfo {
        let mut info = empty_info();
        info.expressions_found = self.failures.len() + self.successes.len();
        info.expressions_failed = self.failures.len();
        info.expressions_resolved = self.successes.len();
        info.resolution_examples = self
            .failures
            .into_iter()
            .chain(self.successes)
            .take(MAX_EXAMPLES)
            .collect();
        info
    }

    /// Evaluate the attributes of `element` that are expressions, in `scope`.
    fn record(&mut self, element: &BytesStart<'_>, path: &str, scope: &ParameterScope) -> bool {
        for attribute in element.attributes() {
            let Ok(attribute) = attribute else {
                return false;
            };
            let Ok(raw) = attribute.normalized_value(XmlVersion::Implicit1_0) else {
                return false;
            };
            let value: Result<OSString, serde::de::value::Error> =
                OSString::deserialize(raw.as_ref().into_deserializer());
            let is_expression = value.is_ok_and(|value| value.as_expression().is_some());
            if !is_expression {
                continue;
            }
            let location = format!("{}/@{}", path, attribute.key.as_ref());
            let (resolved, list) = match scope.resolve_attribute(&raw) {
                Ok(resolved) => (resolved.unwrap_or_default(), &mut self.successes),
                Err(error) => (error.to_string(), &mut self.failures),
            };
            list.push(ExpressionResolutionExample {
                original: raw.into_owned(),
                resolved,
                location,
            });
        }
        true
    }
}

/// The unescaped value of the attribute `key` of `element`.
fn attribute(element: &BytesStart<'_>, key: &str) -> Option<String> {
    element
        .attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok())
        .map(|v| v.into_owned())
}

/// Walk the serialized document. Returns `None` if the XML does not read.
fn scan_xml(xml: &str) -> Option<ExpressionAnalysisInfo> {
    let mut reader = Reader::from_str(xml);
    let mut scope = ParameterScope::new();
    let mut open: Vec<OpenElement> = Vec::new();
    // The elements inside a `ParameterDeclaration` (its constraint groups). They are uses, so
    // they see all declarations of the `ParameterDeclarations`: the walk evaluates them at the
    // end of that element, as the parser does.
    let mut deferred: Vec<(BytesStart<'static>, String)> = Vec::new();
    let mut scan = Scan {
        failures: Vec::new(),
        successes: Vec::new(),
    };
    loop {
        let (element, empty) = match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(element) => (element, false),
            Event::Empty(element) => (element, true),
            Event::End(_) => {
                let closed = open.pop()?;
                if closed.has_frame {
                    scope.pop_frame().ok()?;
                }
                if closed.name == "ParameterDeclarations" {
                    for (element, path) in deferred.drain(..) {
                        if !scan.record(&element, &path, &scope) {
                            return None;
                        }
                    }
                }
                continue;
            }
            _ => continue,
        };
        let name = element.name().as_ref().to_owned();

        // The declarations of the root element are the globals, in the root frame of the
        // scope. Each other element that declares parameters opens a frame for its subtree.
        if name == "ParameterDeclarations" && !empty && open.len() > 1 {
            if let Some(owner) = open.last_mut().filter(|owner| !owner.has_frame) {
                owner.has_frame = true;
                scope.push_frame();
            }
        }

        let segment = match attribute(&element, "name") {
            Some(value) => format!("{}[@name='{}']", name, value),
            None => name.clone(),
        };
        let path = open
            .iter()
            .map(|e| e.segment.as_str())
            .chain([segment.as_str()])
            .fold(String::new(), |path, segment| path + "/" + segment);
        if open.iter().any(|e| e.name == "ParameterDeclaration") {
            deferred.push((element.clone().into_owned(), path));
        } else if !scan.record(&element, &path, &scope) {
            return None;
        }

        // A declaration is visible after its own element. A declaration that is not valid
        // (section 9.1) is not declared, so an expression that uses it fails.
        if name == "ParameterDeclaration"
            && open
                .last()
                .is_some_and(|e| e.name == "ParameterDeclarations")
        {
            let text = |key| attribute(&element, key).unwrap_or_default();
            let _ = scope.declare(&text("name"), &text("parameterType"), &text("value"));
        }

        if !empty {
            open.push(OpenElement {
                segment,
                name,
                has_frame: false,
            });
        }
    }
    Some(scan.into_info())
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

/// Evaluate the expressions in the names of the entities and of their catalog references,
/// with the global `parameters` only.
///
/// This is the set of attributes that Munin's analyzer reads. It is the fallback for a
/// document that does not serialize.
fn scan_names(
    document: &OpenScenario,
    parameters: &HashMap<String, String>,
) -> ExpressionAnalysisInfo {
    let mut result = empty_info();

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
