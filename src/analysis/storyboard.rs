//! The detailed init, detailed act, execution-flow and timeline sections.

use super::analyzer::text_or;
use super::maneuvers::ResolvedManeuvers;
use super::types::*;
use crate::types::actions::wrappers::GlobalAction;
use crate::types::conditions::{ByValueConditionChoice, EntityCondition};
use crate::types::environment::{road::RoadCondition, weather::Weather};
use crate::types::positions::PositionChoice;
use crate::types::scenario::init::{
    EnvironmentActionChoice, GlobalActionChoice, Init, LongitudinalAction,
    LongitudinalActionChoice, PrivateActionChoice,
};
use crate::types::scenario::story::{ScenarioStory, StoryActionChoice, StoryPrivateActionChoice};
use crate::types::scenario::triggers::{ConditionChoice, Trigger};

/// The category of a private action, from its XSD element name.
fn private_action_category(action_type: &str) -> &'static str {
    match action_type {
        "SynchronizeAction" => "Coordination",
        "ControllerAction" | "ActivateControllerAction" => "Control",
        "VisibilityAction" | "AppearanceAction" => "Appearance",
        "TrailerAction" => "Vehicle",
        // LongitudinalAction, LateralAction, TeleportAction, RoutingAction
        _ => "Movement",
    }
}

/// The XSD element name of a private action in a story.
fn story_private_action_type(action: &StoryPrivateActionChoice) -> &'static str {
    match action {
        StoryPrivateActionChoice::LongitudinalAction(_) => "LongitudinalAction",
        StoryPrivateActionChoice::LateralAction(_) => "LateralAction",
        StoryPrivateActionChoice::VisibilityAction(_) => "VisibilityAction",
        StoryPrivateActionChoice::SynchronizeAction(_) => "SynchronizeAction",
        StoryPrivateActionChoice::ActivateControllerAction(_) => "ActivateControllerAction",
        StoryPrivateActionChoice::ControllerAction(_) => "ControllerAction",
        StoryPrivateActionChoice::TeleportAction(_) => "TeleportAction",
        StoryPrivateActionChoice::RoutingAction(_) => "RoutingAction",
        StoryPrivateActionChoice::AppearanceAction(_) => "AppearanceAction",
        StoryPrivateActionChoice::TrailerAction(_) => "TrailerAction",
    }
}

/// The XSD element name of a global action in a story.
fn global_action_type(action: &GlobalAction) -> &'static str {
    match action {
        GlobalAction::EnvironmentAction(_) => "EnvironmentAction",
        GlobalAction::EntityAction(_) => "EntityAction",
        GlobalAction::InfrastructureAction(_) => "InfrastructureAction",
        GlobalAction::SetMonitorAction(_) => "SetMonitorAction",
        GlobalAction::ParameterAction(_) => "ParameterAction",
        GlobalAction::TrafficAction(_) => "TrafficAction",
        GlobalAction::VariableAction(_) => "VariableAction",
    }
}

/// The XSD element name of the position.
fn position_type(position: &PositionChoice) -> &'static str {
    match position {
        PositionChoice::WorldPosition(_) => "WorldPosition",
        PositionChoice::RelativeWorldPosition(_) => "RelativeWorldPosition",
        PositionChoice::RelativeObjectPosition(_) => "RelativeObjectPosition",
        PositionChoice::RoadPosition(_) => "RoadPosition",
        PositionChoice::RelativeRoadPosition(_) => "RelativeRoadPosition",
        PositionChoice::LanePosition(_) => "LanePosition",
        PositionChoice::RelativeLanePosition(_) => "RelativeLanePosition",
        PositionChoice::RoutePosition(_) => "RoutePosition",
        PositionChoice::GeoPosition(_) => "GeoPosition",
        PositionChoice::TrajectoryPosition(_) => "TrajectoryPosition",
    }
}

/// Describe the init: the actions of each entity, and the environment.
pub(super) fn analyze_init(init: &Init) -> DetailedInitAnalysis {
    let mut analysis = DetailedInitAnalysis {
        entity_initializations: Vec::new(),
        environment_setup: None,
    };

    for global in &init.actions.global_actions {
        let GlobalActionChoice::EnvironmentAction(env_action) = &global.action else {
            continue;
        };
        let EnvironmentActionChoice::Environment(environment) = &env_action.action else {
            continue;
        };
        analysis.environment_setup = Some(EnvironmentSetup {
            time_of_day: environment
                .time_of_day
                .as_ref()
                .map(|t| t.date_time.to_string()),
            weather_description: environment.weather.as_ref().map(weather_text),
            road_conditions: environment.road_condition.as_ref().map(road_condition_text),
        });
    }

    for private in &init.actions.private_actions {
        let mut entity_init = EntityInitialization {
            entity_name: text_or(&private.entity_ref, "Unknown"),
            position_info: None,
            speed_info: None,
            actions: Vec::new(),
        };

        for action in private.private_actions.iter() {
            let action_type = action.action_type();
            entity_init.actions.push(InitActionDetail {
                action_type: action_type.to_string(),
                action_category: private_action_category(action_type).to_string(),
            });

            match &action.action {
                PrivateActionChoice::TeleportAction(teleport) => {
                    entity_init.position_info = Some(position_info(&teleport.position.position));
                }
                PrivateActionChoice::LongitudinalAction(longitudinal) => {
                    entity_init.speed_info = speed_info(longitudinal);
                }
                _ => {}
            }
        }

        analysis.entity_initializations.push(entity_init);
    }

    analysis
}

/// The type, coordinates and heading of a position.
pub(super) fn position_info(choice: &PositionChoice) -> PositionInfo {
    let (coordinates, heading) = match choice {
        PositionChoice::WorldPosition(p) => (
            Some(format!("X: {}, Y: {}", p.x, p.y)),
            p.h.as_ref().map(ToString::to_string),
        ),
        PositionChoice::LanePosition(p) => (
            Some(format!(
                "Road: {}, Lane: {}, S: {}",
                p.road_id, p.lane_id, p.s
            )),
            p.orientation
                .as_ref()
                .and_then(|o| o.h.as_ref())
                .map(ToString::to_string),
        ),
        _ => (None, None),
    };
    PositionInfo {
        position_type: position_type(choice).to_string(),
        coordinates,
        heading,
    }
}

/// The target speed of a speed action. Any other longitudinal action gives `None`.
pub(super) fn speed_info(longitudinal: &LongitudinalAction) -> Option<SpeedInfo> {
    let LongitudinalActionChoice::SpeedAction(speed) = &longitudinal.action else {
        return None;
    };
    let target = &speed.speed_action_target.target;
    if let Some(absolute) = target.as_absolute() {
        Some(SpeedInfo {
            speed_value: absolute.value.to_string(),
            speed_type: "Absolute".to_string(),
        })
    } else {
        target.as_relative().map(|relative| SpeedInfo {
            speed_value: format!("{} (relative to {})", relative.value, relative.entity_ref),
            speed_type: "Relative".to_string(),
        })
    }
}

/// The attributes of one element as `name value` pairs. An absent attribute gives no pair.
fn attributes(pairs: &[(&str, Option<String>)]) -> Vec<String> {
    pairs
        .iter()
        .filter_map(|(name, value)| value.as_ref().map(|v| format!("{name} {v}")))
        .collect()
}

fn text<T: ToString>(value: &Option<T>) -> Option<String> {
    value.as_ref().map(ToString::to_string)
}

/// The weather as plain text: the attributes with their schema names, then each child element
/// with its own attributes in brackets.
fn weather_text(weather: &Weather) -> String {
    let mut parts = attributes(&[
        ("cloudState", text(&weather.cloud_state)),
        ("atmosphericPressure", text(&weather.atmospheric_pressure)),
        ("temperature", text(&weather.temperature)),
        (
            "fractionalCloudCover",
            text(&weather.fractional_cloud_cover),
        ),
    ]);
    let mut child =
        |name: &str, attrs: Vec<String>| parts.push(format!("{name} ({})", attrs.join(", ")));
    if let Some(sun) = &weather.sun {
        child(
            "Sun",
            attributes(&[
                ("intensity", text(&sun.intensity)),
                ("azimuth", Some(sun.azimuth.to_string())),
                ("elevation", Some(sun.elevation.to_string())),
                ("illuminance", text(&sun.illuminance)),
            ]),
        );
    }
    if let Some(fog) = &weather.fog {
        child(
            "Fog",
            attributes(&[("visualRange", Some(fog.visual_range.to_string()))]),
        );
    }
    if let Some(precipitation) = &weather.precipitation {
        child(
            "Precipitation",
            attributes(&[
                (
                    "precipitationType",
                    Some(precipitation.precipitation_type.to_string()),
                ),
                ("intensity", text(&precipitation.intensity)),
                (
                    "precipitationIntensity",
                    text(&precipitation.precipitation_intensity),
                ),
            ]),
        );
    }
    if let Some(wind) = &weather.wind {
        child(
            "Wind",
            attributes(&[
                ("direction", Some(wind.direction.to_string())),
                ("speed", Some(wind.speed.to_string())),
            ]),
        );
    }
    if let Some(dome) = &weather.dome_image {
        child(
            "DomeImage",
            attributes(&[
                ("filepath", Some(dome.dome_file.filepath.clone())),
                ("azimuthOffset", text(&dome.azimuth_offset)),
            ]),
        );
    }
    parts.join(", ")
}

/// The road condition as plain text: the attributes with their schema names.
fn road_condition_text(road: &RoadCondition) -> String {
    let mut parts = attributes(&[
        (
            "frictionScaleFactor",
            Some(road.friction_scale_factor.to_string()),
        ),
        ("wetness", text(&road.wetness)),
    ]);
    if let Some(properties) = &road.properties {
        parts.push(format!(
            "Properties (Property {}, File {})",
            properties.properties.len(),
            properties.files.len()
        ));
    }
    parts.join(", ")
}

/// The rule and the value of a value condition.
fn value_condition_text(condition: &ByValueConditionChoice) -> String {
    match condition {
        ByValueConditionChoice::ParameterCondition(c) => {
            format!("{} {} {}", c.parameter_ref, c.rule, c.value)
        }
        ByValueConditionChoice::TimeOfDayCondition(c) => format!("{} {}", c.rule, c.date_time),
        ByValueConditionChoice::SimulationTimeCondition(c) => format!("{} {}", c.rule, c.value),
        ByValueConditionChoice::StoryboardElementStateCondition(c) => format!(
            "{} {} {}",
            c.storyboard_element_type, c.storyboard_element_ref, c.state
        ),
        ByValueConditionChoice::UserDefinedValueCondition(c) => {
            format!("{} {} {}", c.name, c.rule, c.value)
        }
        ByValueConditionChoice::TrafficSignalCondition(c) => format!("{} {}", c.name, c.state),
        ByValueConditionChoice::TrafficSignalControllerCondition(c) => {
            format!("{} {}", c.traffic_signal_controller_ref, c.phase)
        }
        ByValueConditionChoice::VariableCondition(c) => {
            format!("{} {} {}", c.variable_ref, c.rule, c.value)
        }
    }
}

/// The XSD element name of a value condition.
fn value_condition_type(condition: &ByValueConditionChoice) -> &'static str {
    match condition {
        ByValueConditionChoice::ParameterCondition(_) => "ParameterCondition",
        ByValueConditionChoice::TimeOfDayCondition(_) => "TimeOfDayCondition",
        ByValueConditionChoice::SimulationTimeCondition(_) => "SimulationTimeCondition",
        ByValueConditionChoice::StoryboardElementStateCondition(_) => {
            "StoryboardElementStateCondition"
        }
        ByValueConditionChoice::UserDefinedValueCondition(_) => "UserDefinedValueCondition",
        ByValueConditionChoice::TrafficSignalCondition(_) => "TrafficSignalCondition",
        ByValueConditionChoice::TrafficSignalControllerCondition(_) => {
            "TrafficSignalControllerCondition"
        }
        ByValueConditionChoice::VariableCondition(_) => "VariableCondition",
    }
}

/// The XSD element name of an entity condition.
fn entity_condition_type(condition: &EntityCondition) -> &'static str {
    match condition {
        EntityCondition::EndOfRoad(_) => "EndOfRoadCondition",
        EntityCondition::Collision(_) => "CollisionCondition",
        EntityCondition::Offroad(_) => "OffroadCondition",
        EntityCondition::TimeHeadway(_) => "TimeHeadwayCondition",
        EntityCondition::TimeToCollision(_) => "TimeToCollisionCondition",
        EntityCondition::Acceleration(_) => "AccelerationCondition",
        EntityCondition::StandStill(_) => "StandStillCondition",
        EntityCondition::Speed(_) => "SpeedCondition",
        EntityCondition::RelativeSpeed(_) => "RelativeSpeedCondition",
        EntityCondition::TraveledDistance(_) => "TraveledDistanceCondition",
        EntityCondition::ReachPosition(_) => "ReachPositionCondition",
        EntityCondition::Distance(_) => "DistanceCondition",
        EntityCondition::RelativeDistance(_) => "RelativeDistanceCondition",
        EntityCondition::RelativeClearance(_) => "RelativeClearanceCondition",
        EntityCondition::Angle(_) => "AngleCondition",
        EntityCondition::RelativeAngle(_) => "RelativeAngleCondition",
    }
}

/// One entry for each condition of `trigger`, with the index of its condition group.
fn analyze_trigger(trigger: Option<&Trigger>) -> Vec<ConditionAnalysis> {
    let Some(trigger) = trigger else {
        return Vec::new();
    };
    let mut conditions = Vec::new();
    for (group_index, group) in trigger.condition_groups.iter().enumerate() {
        for condition in group.conditions.iter() {
            let (condition_type, trigger_value) = match &condition.choice {
                ConditionChoice::ByValueCondition(c) => (
                    value_condition_type(&c.choice),
                    Some(value_condition_text(&c.choice)),
                ),
                ConditionChoice::ByEntityCondition(c) => {
                    (entity_condition_type(&c.entity_condition), None)
                }
            };
            conditions.push(ConditionAnalysis {
                condition_group: group_index,
                condition_name: text_or(&condition.name, "Unknown"),
                condition_type: condition_type.to_string(),
                trigger_value,
            });
        }
    }
    conditions
}

/// Describe each act of each story, down to the actions and the triggers.
pub(super) fn analyze_acts(
    stories: &[ScenarioStory],
    resolved: &ResolvedManeuvers,
) -> Vec<DetailedActAnalysis> {
    let mut detailed_acts = Vec::new();

    for (story_index, story) in stories.iter().enumerate() {
        let story_name = text_or(&story.name, "Unknown");
        for (act_index, act) in story.acts.iter().enumerate() {
            let maneuver_groups = act
                .maneuver_groups
                .iter()
                .enumerate()
                .map(|(group_index, group)| DetailedManeuverGroupAnalysis {
                    group_name: text_or(&group.name, "Unknown"),
                    actors: group
                        .actors
                        .entity_refs
                        .iter()
                        .map(|r| text_or(&r.entity_ref, "Unknown"))
                        .collect(),
                    maximum_execution_count: group.maximum_execution_count.as_literal().copied(),
                    maneuvers: resolved
                        .of((story_index, act_index, group_index), group)
                        .map(|maneuver| DetailedManeuverAnalysis {
                            maneuver_name: text_or(&maneuver.name, "Unknown"),
                            events: maneuver
                                .events
                                .iter()
                                .map(|event| DetailedEventAnalysis {
                                    event_name: text_or(&event.name, "Unknown"),
                                    priority: event.priority.to_string(),
                                    start_conditions: analyze_trigger(event.start_trigger.as_ref()),
                                    actions: event
                                        .actions
                                        .iter()
                                        .map(|action| {
                                            let (action_type, action_category) = match &action
                                                .action
                                            {
                                                StoryActionChoice::PrivateAction(p) => {
                                                    let t = story_private_action_type(&p.action);
                                                    (t, private_action_category(t))
                                                }
                                                StoryActionChoice::GlobalAction(g) => {
                                                    (global_action_type(&g.action), "Global")
                                                }
                                                StoryActionChoice::UserDefinedAction(_) => {
                                                    ("UserDefinedAction", "Custom")
                                                }
                                            };
                                            EventActionAnalysis {
                                                action_name: text_or(&action.name, "Unknown"),
                                                action_type: action_type.to_string(),
                                                action_category: action_category.to_string(),
                                            }
                                        })
                                        .collect(),
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect();

            detailed_acts.push(DetailedActAnalysis {
                act_name: text_or(&act.name, "Unknown"),
                story_name: story_name.clone(),
                execution_order: act_index as u32 + 1,
                start_conditions: analyze_trigger(act.start_trigger.as_ref()),
                stop_conditions: analyze_trigger(act.stop_trigger.as_ref()),
                maneuver_groups,
            });
        }
    }

    detailed_acts
}

/// The storyboard tree as a flat list, depth first, and one timeline step for each act.
pub(super) fn analyze_execution_flow(
    stories: &[ScenarioStory],
    resolved: &ResolvedManeuvers,
) -> (Vec<FlowStep>, Vec<TimelineStep>) {
    let mut flow = Vec::new();
    let mut timeline = Vec::new();
    let mut step_order = 0u32;

    for (story_index, story) in stories.iter().enumerate() {
        flow.push(FlowStep {
            step_name: text_or(&story.name, "Unknown"),
            level: 0,
            description: format!("Story with {} acts", story.acts.len()),
        });

        for (act_index, act) in story.acts.iter().enumerate() {
            let act_name = text_or(&act.name, "Unknown");
            flow.push(FlowStep {
                step_name: act_name.clone(),
                level: 1,
                description: format!("Act with {} maneuver groups", act.maneuver_groups.len()),
            });

            step_order += 1;
            let mut actors_involved: Vec<String> = Vec::new();
            for entity_ref in act
                .maneuver_groups
                .iter()
                .flat_map(|group| group.actors.entity_refs.iter())
            {
                let actor = text_or(&entity_ref.entity_ref, "Unknown");
                if !actors_involved.contains(&actor) {
                    actors_involved.push(actor);
                }
            }
            timeline.push(TimelineStep {
                step_order,
                step_name: act_name,
                step_type: "Act".to_string(),
                actors_involved,
            });

            for (group_index, group) in act.maneuver_groups.iter().enumerate() {
                let maneuvers: Vec<_> = resolved
                    .of((story_index, act_index, group_index), group)
                    .collect();
                flow.push(FlowStep {
                    step_name: text_or(&group.name, "Unknown"),
                    level: 2,
                    description: format!(
                        "ManeuverGroup with {} maneuvers for {} actors",
                        maneuvers.len(),
                        group.actors.entity_refs.len()
                    ),
                });

                for maneuver in maneuvers {
                    flow.push(FlowStep {
                        step_name: text_or(&maneuver.name, "Unknown"),
                        level: 3,
                        description: format!("Maneuver with {} events", maneuver.events.len()),
                    });

                    for event in maneuver.events.iter() {
                        flow.push(FlowStep {
                            step_name: text_or(&event.name, "Unknown"),
                            level: 4,
                            description: format!("Event with {} actions", event.actions.len()),
                        });
                    }
                }
            }
        }
    }

    (flow, timeline)
}
