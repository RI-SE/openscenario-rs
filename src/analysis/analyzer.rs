//! The entity, storyboard, parameter and catalog-location sections.

use super::maneuvers::ResolvedManeuvers;
use super::storyboard;
use super::types::*;
use crate::types::basic::Value;
use crate::types::scenario::init::PrivateActionChoice;
use crate::types::scenario::storyboard::OpenScenario;
use std::fmt;

/// The literal text of `value`, or `default` if it is a parameter reference or an expression.
pub(super) fn text_or(value: &Value<String>, default: &str) -> String {
    value
        .as_literal()
        .map_or_else(|| default.to_string(), Clone::clone)
}

/// An enumeration value as its variant name (`Car`, `Double`). A parameter reference or an
/// expression gives its source text (`$category`).
fn enum_value_name<T: fmt::Debug + fmt::Display>(value: &Value<T>) -> String {
    match value {
        Value::Literal(v) => format!("{:?}", v),
        other => other.to_string(),
    }
}

/// Count the entities and describe each one.
pub(super) fn analyze_entities(document: &OpenScenario) -> EntitySummary {
    let mut summary = EntitySummary {
        total_entities: 0,
        vehicles: 0,
        pedestrians: 0,
        misc_objects: 0,
        catalog_references: 0,
        inline_definitions: 0,
        entity_details: Vec::new(),
    };

    let Some(entities) = &document.entities else {
        return summary;
    };
    summary.total_entities = entities.scenario_objects.len();

    for entity in &entities.scenario_objects {
        let entity_name = text_or(&entity.name, "Unknown");

        let (entity_type, name, category) = if let Some(vehicle) = entity.vehicle() {
            summary.vehicles += 1;
            summary.inline_definitions += 1;
            (
                "Vehicle",
                text_or(&vehicle.name, "Unknown"),
                enum_value_name(&vehicle.vehicle_category),
            )
        } else if let Some(pedestrian) = entity.pedestrian() {
            summary.pedestrians += 1;
            summary.inline_definitions += 1;
            (
                "Pedestrian",
                text_or(&pedestrian.name, "Unknown"),
                enum_value_name(&pedestrian.pedestrian_category),
            )
        } else if let Some(misc_object) = entity.misc_object() {
            summary.misc_objects += 1;
            summary.inline_definitions += 1;
            (
                "MiscObject",
                text_or(&misc_object.name, "Unknown"),
                enum_value_name(&misc_object.misc_object_category),
            )
        } else if let Some(catalog_ref) = entity.catalog_reference() {
            // The document does not say which kind of entity the entry is. The count and the
            // type stay "Vehicle", as in Munin's analyzer; `catalog_resolution` has the kind.
            summary.vehicles += 1;
            summary.catalog_references += 1;
            let catalog_name = text_or(&catalog_ref.catalog_name, "Unknown");
            let entry_name = text_or(&catalog_ref.entry_name, "Unknown");
            summary.entity_details.push(EntityDetail {
                entity_name,
                entity_type: "Vehicle".to_string(),
                definition_type: "CatalogReference".to_string(),
                name: entry_name.clone(),
                category: "catalog-referenced".to_string(),
                catalog_info: Some(CatalogReferenceInfo {
                    catalog_name,
                    entry_name,
                }),
            });
            continue;
        } else {
            continue;
        };

        summary.entity_details.push(EntityDetail {
            entity_name,
            entity_type: entity_type.to_string(),
            definition_type: "Inline".to_string(),
            name,
            category,
            catalog_info: None,
        });
    }

    summary
}

/// Count the parts of the storyboard and describe the init actions and the acts, the
/// execution flow and the timeline.
pub(super) fn analyze_storyboard(
    document: &OpenScenario,
    maneuvers: &ResolvedManeuvers,
) -> StoryboardSummary {
    let mut summary = StoryboardSummary {
        init_actions_count: 0,
        init_global_actions: 0,
        init_private_actions: 0,
        init_private_action_count: 0,
        stories_count: 0,
        acts_count: 0,
        maneuver_groups_count: 0,
        maneuvers_count: 0,
        events_count: 0,
        actions_count: 0,
        unique_actors: Vec::new(),
        initialization_details: Vec::new(),
        act_details: Vec::new(),
        detailed_init: DetailedInitAnalysis {
            entity_initializations: Vec::new(),
            environment_setup: None,
        },
        detailed_acts: Vec::new(),
        execution_flow: Vec::new(),
        timeline: Vec::new(),
    };

    let Some(storyboard) = &document.storyboard else {
        return summary;
    };

    let actions = &storyboard.init.actions;
    summary.init_global_actions = actions.global_actions.len();
    summary.init_private_actions = actions.private_actions.len();
    summary.init_private_action_count = actions
        .private_actions
        .iter()
        .map(|private| private.private_actions.len())
        .sum();
    summary.init_actions_count = summary.init_global_actions + summary.init_private_actions;

    for private in &actions.private_actions {
        let entity_name = text_or(&private.entity_ref, "Unknown");
        for private_action in private.private_actions.iter() {
            let (action_type, position_info, speed_info) = match &private_action.action {
                PrivateActionChoice::TeleportAction(teleport) => (
                    "TeleportAction",
                    Some({
                        let position = storyboard::position_info(&teleport.position.position);
                        match position.coordinates {
                            Some(coordinates) => {
                                format!("{} ({})", position.position_type, coordinates)
                            }
                            None => position.position_type,
                        }
                    }),
                    None,
                ),
                PrivateActionChoice::LongitudinalAction(longitudinal) => (
                    "LongitudinalAction",
                    None,
                    storyboard::speed_info(longitudinal)
                        .map(|speed| format!("{} {}", speed.speed_type, speed.speed_value)),
                ),
                _ => ("Unknown", None, None),
            };
            summary.initialization_details.push(InitializationDetail {
                entity_name: entity_name.clone(),
                action_type: action_type.to_string(),
                position_info,
                speed_info,
            });
        }
    }

    summary.stories_count = storyboard.stories.len();
    for (story_index, story) in storyboard.stories.iter().enumerate() {
        summary.acts_count += story.acts.len();
        for (act_index, act) in story.acts.iter().enumerate() {
            let mut act_detail = ActDetail {
                act_name: text_or(&act.name, "Unknown"),
                maneuver_group_count: act.maneuver_groups.len(),
                maneuver_count: 0,
                event_count: 0,
                action_count: 0,
                actors: Vec::new(),
            };
            summary.maneuver_groups_count += act.maneuver_groups.len();

            for (group_index, group) in act.maneuver_groups.iter().enumerate() {
                let group_maneuvers: Vec<_> = maneuvers
                    .of((story_index, act_index, group_index), group)
                    .collect();
                summary.maneuvers_count += group_maneuvers.len();
                act_detail.maneuver_count += group_maneuvers.len();

                for entity_ref in &group.actors.entity_refs {
                    let actor = text_or(&entity_ref.entity_ref, "Unknown");
                    if !summary.unique_actors.contains(&actor) {
                        summary.unique_actors.push(actor.clone());
                    }
                    if !act_detail.actors.contains(&actor) {
                        act_detail.actors.push(actor);
                    }
                }

                for maneuver in group_maneuvers {
                    summary.events_count += maneuver.events.len();
                    act_detail.event_count += maneuver.events.len();
                    for event in maneuver.events.iter() {
                        summary.actions_count += event.actions.len();
                        act_detail.action_count += event.actions.len();
                    }
                }
            }

            summary.act_details.push(act_detail);
        }
    }

    summary.detailed_init = storyboard::analyze_init(&storyboard.init);
    summary.detailed_acts = storyboard::analyze_acts(&storyboard.stories, maneuvers);
    (summary.execution_flow, summary.timeline) =
        storyboard::analyze_execution_flow(&storyboard.stories, maneuvers);

    summary
}

/// List the global parameter declarations.
pub(super) fn analyze_parameters(document: &OpenScenario) -> ParameterInfo {
    let mut info = ParameterInfo {
        total_parameters: 0,
        parameters: Vec::new(),
    };

    if let Some(params) = &document.parameter_declarations {
        info.total_parameters = params.parameter_declarations.len();
        for param in &params.parameter_declarations {
            info.parameters.push(ParameterDetail {
                name: text_or(&param.name, "Unknown"),
                value: text_or(&param.value, "N/A"),
                parameter_type: enum_value_name(&param.parameter_type),
            });
        }
    }

    info
}

/// Tell which catalog locations the document declares.
pub(super) fn analyze_catalogs(document: &OpenScenario) -> CatalogInfo {
    let locations = document.catalog_locations.as_ref();
    let has = |f: fn(&crate::types::catalogs::locations::CatalogLocations) -> bool| {
        locations.is_some_and(f)
    };
    CatalogInfo {
        has_catalog_locations: locations.is_some(),
        vehicle_catalog: has(|l| l.vehicle_catalog.is_some()),
        pedestrian_catalog: has(|l| l.pedestrian_catalog.is_some()),
        misc_object_catalog: has(|l| l.misc_object_catalog.is_some()),
        controller_catalog: has(|l| l.controller_catalog.is_some()),
        environment_catalog: has(|l| l.environment_catalog.is_some()),
        maneuver_catalog: has(|l| l.maneuver_catalog.is_some()),
        trajectory_catalog: has(|l| l.trajectory_catalog.is_some()),
        route_catalog: has(|l| l.route_catalog.is_some()),
    }
}
