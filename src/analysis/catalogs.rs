//! The catalog-resolution section.
//!
//! This section resolves the catalog reference of each entity and of each `ObjectController`.
//! The references of the maneuver groups are resolved in `maneuvers.rs` with the same code.
//! It uses the same code as `parse_from_file_resolved`. That code finds the entry by catalog
//! name and entry name, and gives the parameters of the entry the values that the reference
//! assigns. A reference that does not resolve gives a result with `success: false`.

use super::analyzer::text_or;
use super::types::*;
use crate::parser::resolve::resolve_catalog_entry;
use crate::types::basic::{Directory, OSString, Value};
use crate::types::catalogs::locations::CatalogLocations;
use crate::types::catalogs::references::ManeuverCatalogReference;
use crate::types::catalogs::references::ParameterAssignments;
use crate::types::controllers::Controller;
use crate::types::entities::{MiscObject, Pedestrian, Vehicle};
use crate::types::scenario::story::Maneuver;
use crate::types::scenario::storyboard::OpenScenario;
use std::collections::HashMap;
use std::path::Path;

/// Resolve the catalog references of the entities in `document`.
///
/// `parameters` are the global parameter values. They resolve a `$name` in a catalog
/// directory, a catalog name, an entry name or an assigned value.
pub(super) fn resolve_catalog_references(
    document: &OpenScenario,
    parameters: &HashMap<String, String>,
    base_dir: &Path,
) -> CatalogResolutionInfo {
    let mut result = CatalogResolutionInfo {
        resolution_attempts: 0,
        resolution_successes: 0,
        resolution_failures: 0,
        resolution_results: Vec::new(),
    };
    let (Some(entities), Some(locations)) = (&document.entities, &document.catalog_locations)
    else {
        return result;
    };
    let resolver = Resolver {
        locations,
        parameters,
        base_dir,
    };

    for entity in &entities.scenario_objects {
        let entity_name = text_or(&entity.name, "Unknown");
        if let Some(reference) = entity.catalog_reference() {
            let detail = resolver.resolve(
                &entity_name,
                "entity",
                &reference.catalog_name,
                &reference.entry_name,
                reference.parameter_assignments.as_ref(),
            );
            record(&mut result, detail);
        }
        for controller in &entity.object_controller {
            if let Some(reference) = controller.catalog_reference() {
                let detail = resolver.resolve(
                    &entity_name,
                    "controller",
                    &reference.catalog_name,
                    &reference.entry_name,
                    reference.parameter_assignments.as_ref(),
                );
                record(&mut result, detail);
            }
        }
    }

    result
}

pub(super) fn record(result: &mut CatalogResolutionInfo, detail: CatalogResolutionDetail) {
    result.resolution_attempts += 1;
    if detail.success {
        result.resolution_successes += 1;
    } else {
        result.resolution_failures += 1;
    }
    result.resolution_results.push(detail);
}

pub(super) struct Resolver<'a> {
    pub(super) locations: &'a CatalogLocations,
    pub(super) parameters: &'a HashMap<String, String>,
    pub(super) base_dir: &'a Path,
}

impl Resolver<'_> {
    /// Resolve one reference. `resolution_type` is `"entity"` or `"controller"`.
    fn resolve(
        &self,
        entity_name: &str,
        resolution_type: &str,
        catalog_name: &OSString,
        entry_name: &OSString,
        assignments: Option<&ParameterAssignments>,
    ) -> CatalogResolutionDetail {
        let (mut detail, properties) = self.resolve_with(
            entity_name,
            resolution_type,
            catalog_name,
            entry_name,
            assignments,
            |resolver, catalog, entry, assignments| {
                resolver.find(resolution_type, catalog, entry, assignments)
            },
        );
        detail.resolved_entity = properties;
        detail
    }

    /// Resolve the reference of a maneuver group. `group_name` is the name of the group.
    /// The maneuver is `None` if the reference does not resolve.
    pub(super) fn resolve_maneuver(
        &self,
        group_name: &str,
        reference: &ManeuverCatalogReference,
    ) -> (CatalogResolutionDetail, Option<Maneuver>) {
        self.resolve_with(
            group_name,
            "maneuver",
            &reference.catalog_name,
            &reference.entry_name,
            reference.parameter_assignments.as_ref(),
            |resolver, catalog, entry, assignments| {
                resolver.find_maneuver(catalog, entry, assignments)
            },
        )
    }

    /// Resolve one reference. `find` looks the entry up from the resolved catalog name, entry
    /// name and assignments, and gives the catalog file with what it read from the entry.
    fn resolve_with<T>(
        &self,
        entity_name: &str,
        resolution_type: &str,
        catalog_name: &OSString,
        entry_name: &OSString,
        assignments: Option<&ParameterAssignments>,
        find: impl FnOnce(&Self, &str, &str, &[(String, String)]) -> Result<(String, T), String>,
    ) -> (CatalogResolutionDetail, Option<T>) {
        let catalog = catalog_name.resolve(self.parameters);
        let entry = entry_name.resolve(self.parameters);
        let mut detail = CatalogResolutionDetail {
            entity_name: entity_name.to_string(),
            catalog_name: catalog
                .as_ref()
                .map_or_else(|_| text_or(catalog_name, "Unknown"), Clone::clone),
            entry_name: entry
                .as_ref()
                .map_or_else(|_| text_or(entry_name, "Unknown"), Clone::clone),
            resolution_type: resolution_type.to_string(),
            success: false,
            error_message: None,
            catalog_file_path: None,
            resolved_entity: None,
        };

        let outcome = match (catalog, entry) {
            (Ok(catalog), Ok(entry)) => self
                .assignments(assignments)
                .and_then(|assignments| find(self, &catalog, &entry, &assignments)),
            (Err(e), _) | (_, Err(e)) => Err(e.to_string()),
        };
        let mut found = None;
        match outcome {
            Ok((file, value)) => {
                detail.success = true;
                detail.catalog_file_path = Some(file);
                found = Some(value);
            }
            Err(message) => detail.error_message = Some(message),
        }
        (detail, found)
    }

    /// Find the maneuver in the maneuver catalog location.
    fn find_maneuver(
        &self,
        catalog: &str,
        entry: &str,
        assignments: &[(String, String)],
    ) -> Result<(String, Maneuver), String> {
        let Some(location) = &self.locations.maneuver_catalog else {
            return Err(format!(
                "entry `{}` of catalog `{}` cannot be located: CatalogLocations declares none of ManeuverCatalog",
                entry, catalog
            ));
        };
        let directory = location
            .directory
            .path
            .resolve(self.parameters)
            .map_err(|e| format!("ManeuverCatalog directory: {}", e))?;
        let directory = self.base_dir.join(directory);
        let (xml, file) =
            resolve_catalog_entry("ManeuverCatalog", &directory, catalog, entry, assignments)
                .map_err(|e| e.to_string())?;
        let maneuver = quick_xml::de::from_str::<Maneuver>(&xml)
            .map_err(|e| format!("resolved entry could not be read: {}", e))?;
        Ok((file.to_string_lossy().into_owned(), maneuver))
    }

    /// The `(parameterRef, value)` pairs of the reference, resolved with the global parameters.
    fn assignments(
        &self,
        assignments: Option<&ParameterAssignments>,
    ) -> Result<Vec<(String, String)>, String> {
        let Some(assignments) = assignments else {
            return Ok(Vec::new());
        };
        assignments
            .assignments
            .iter()
            .map(|a| {
                let name = a.parameter_ref.resolve(self.parameters);
                let value = a.value.resolve(self.parameters);
                name.and_then(|n| value.map(|v| (n, v)))
                    .map_err(|e| e.to_string())
            })
            .collect()
    }

    /// Find the entry in each catalog location that can hold it. The entry must be in
    /// exactly one location.
    fn find(
        &self,
        resolution_type: &str,
        catalog: &str,
        entry: &str,
        assignments: &[(String, String)],
    ) -> Result<(String, ResolvedEntityProperties), String> {
        let l = self.locations;
        let candidates: Vec<(&str, Option<&Directory>)> = if resolution_type == "controller" {
            vec![(
                "ControllerCatalog",
                l.controller_catalog.as_ref().map(|c| &c.directory),
            )]
        } else {
            vec![
                (
                    "VehicleCatalog",
                    l.vehicle_catalog.as_ref().map(|c| &c.directory),
                ),
                (
                    "PedestrianCatalog",
                    l.pedestrian_catalog.as_ref().map(|c| &c.directory),
                ),
                (
                    "MiscObjectCatalog",
                    l.misc_object_catalog.as_ref().map(|c| &c.directory),
                ),
            ]
        };

        let mut found = Vec::new();
        let mut errors = Vec::new();
        for (location, directory) in &candidates {
            let Some(directory) = directory else {
                continue;
            };
            let directory = match directory.path.resolve(self.parameters) {
                Ok(path) => self.base_dir.join(path),
                Err(e) => {
                    errors.push(format!("{} directory: {}", location, e));
                    continue;
                }
            };
            match resolve_catalog_entry(location, &directory, catalog, entry, assignments) {
                Ok((xml, file)) => match properties(location, &xml) {
                    Ok(properties) => found.push((file.to_string_lossy().into_owned(), properties)),
                    Err(e) => errors.push(e),
                },
                Err(e) => errors.push(e.to_string()),
            }
        }

        let names: Vec<&str> = candidates.iter().map(|(location, _)| *location).collect();
        match found.len() {
            1 => Ok(found.remove(0)),
            0 if errors.is_empty() => Err(format!(
                "entry `{}` of catalog `{}` cannot be located: CatalogLocations declares none of {}",
                entry,
                catalog,
                names.join(", ")
            )),
            0 => Err(errors.join("; ")),
            n => Err(format!(
                "entry `{}` of catalog `{}` is in {} catalog locations: {}",
                entry,
                catalog,
                n,
                found
                    .iter()
                    .map(|(file, _)| file.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
}

/// Read the resolved entry XML of the kind that `location` holds.
fn properties(location: &str, xml: &str) -> Result<ResolvedEntityProperties, String> {
    let read_error = |e: quick_xml::DeError| format!("resolved entry could not be read: {}", e);
    match location {
        "VehicleCatalog" => quick_xml::de::from_str::<Vehicle>(xml)
            .map(|v| vehicle_properties(&v))
            .map_err(read_error),
        "PedestrianCatalog" => quick_xml::de::from_str::<Pedestrian>(xml)
            .map(|p| pedestrian_properties(&p))
            .map_err(read_error),
        "MiscObjectCatalog" => quick_xml::de::from_str::<MiscObject>(xml)
            .map(|m| misc_object_properties(&m))
            .map_err(read_error),
        _ => quick_xml::de::from_str::<Controller>(xml)
            .map(|c| controller_properties(&c))
            .map_err(read_error),
    }
}

fn number(value: &Value<f64>) -> Option<f64> {
    value.as_literal().copied()
}

fn bounding_box(bb: &crate::types::geometry::shapes::BoundingBox) -> Option<BoundingBoxInfo> {
    let d = &bb.dimensions;
    Some(BoundingBoxInfo {
        length: number(&d.length)?,
        width: number(&d.width)?,
        height: number(&d.height)?,
    })
}

fn vehicle_properties(vehicle: &Vehicle) -> ResolvedEntityProperties {
    let category = vehicle.vehicle_category.to_string();
    let axles = &vehicle.axles;
    ResolvedEntityProperties {
        entity_type: "Vehicle".to_string(),
        name: text_or(&vehicle.name, "Unknown"),
        category: Some(category.clone()),
        mass: vehicle.mass.as_ref().and_then(number),
        bounding_box: bounding_box(&vehicle.bounding_box),
        vehicle_info: Some(VehicleInfo {
            vehicle_category: category,
            axle_count: usize::from(axles.front_axle.is_some()) + 1 + axles.additional_axles.len(),
            max_speed: number(&vehicle.performance.max_speed),
            max_acceleration: number(&vehicle.performance.max_acceleration),
            max_deceleration: number(&vehicle.performance.max_deceleration),
        }),
        pedestrian_info: None,
    }
}

fn pedestrian_properties(pedestrian: &Pedestrian) -> ResolvedEntityProperties {
    let category = pedestrian.pedestrian_category.to_string();
    ResolvedEntityProperties {
        entity_type: "Pedestrian".to_string(),
        name: text_or(&pedestrian.name, "Unknown"),
        category: Some(category.clone()),
        mass: number(&pedestrian.mass),
        bounding_box: bounding_box(&pedestrian.bounding_box),
        vehicle_info: None,
        pedestrian_info: Some(PedestrianInfo {
            pedestrian_category: category,
            model_type: pedestrian.model.clone(),
        }),
    }
}

fn misc_object_properties(misc_object: &MiscObject) -> ResolvedEntityProperties {
    ResolvedEntityProperties {
        entity_type: "MiscObject".to_string(),
        name: text_or(&misc_object.name, "Unknown"),
        category: Some(misc_object.misc_object_category.to_string()),
        mass: number(&misc_object.mass),
        bounding_box: bounding_box(&misc_object.bounding_box),
        vehicle_info: None,
        pedestrian_info: None,
    }
}

fn controller_properties(controller: &Controller) -> ResolvedEntityProperties {
    ResolvedEntityProperties {
        entity_type: "Controller".to_string(),
        name: text_or(&controller.name, "Unknown"),
        category: controller.controller_type.as_ref().map(ToString::to_string),
        mass: None,
        bounding_box: None,
        vehicle_info: None,
        pedestrian_info: None,
    }
}
