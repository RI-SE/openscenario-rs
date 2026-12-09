//! The public `openscenario_rs::analysis` API on the fixtures in `tests/data/analysis/`.
//!
//! Each row of the table analyzes one fixture and asserts values that the fixture sets,
//! so a section that comes back empty fails the test.

#![cfg(feature = "analysis")]

use openscenario_rs::analysis::{
    analyze_file, format_text, ConditionAnalysis, DetailedEventAnalysis, ScenarioAnalysis,
};
use std::path::Path;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/analysis")
        .join(name)
}

fn check_scenario(a: &ScenarioAnalysis) {
    assert_eq!(a.document_type, "Scenario");

    let h = &a.header_info;
    assert_eq!(
        h.description,
        "Analysis fixture: catalog references, parameters and expressions"
    );
    assert_eq!(h.author, "openscenario-rs");
    assert_eq!(h.date, "2026-12-09T10:00:00");
    assert_eq!((h.rev_major, h.rev_minor), (1, 3));

    let e = &a.entity_summary;
    assert_eq!(
        (
            e.total_entities,
            e.vehicles,
            e.pedestrians,
            e.misc_objects,
            e.catalog_references,
            e.inline_definitions
        ),
        (5, 3, 1, 1, 2, 3)
    );
    let details: Vec<(&str, &str, &str, &str, &str)> = e
        .entity_details
        .iter()
        .map(|d| {
            (
                d.entity_name.as_str(),
                d.entity_type.as_str(),
                d.definition_type.as_str(),
                d.name.as_str(),
                d.category.as_str(),
            )
        })
        .collect();
    assert_eq!(
        details,
        [
            (
                "Ego",
                "Vehicle",
                "CatalogReference",
                "sedan",
                "catalog-referenced"
            ),
            (
                "Ghost",
                "Vehicle",
                "CatalogReference",
                "hovercraft",
                "catalog-referenced"
            ),
            ("Truck", "Vehicle", "Inline", "Unknown", "Truck"),
            ("Walker", "Pedestrian", "Inline", "Unknown", "Pedestrian"),
            ("Cone", "MiscObject", "Inline", "cone", "Obstacle"),
        ]
    );
    let ego_ref = e.entity_details[0].catalog_info.as_ref().unwrap();
    assert_eq!(
        (ego_ref.catalog_name.as_str(), ego_ref.entry_name.as_str()),
        ("AnalysisVehicles", "sedan")
    );

    let s = a.storyboard_summary.as_ref().unwrap();
    assert_eq!(
        (
            s.init_actions_count,
            s.init_global_actions,
            s.init_private_actions,
            s.init_private_action_count,
            s.stories_count,
            s.acts_count,
            s.maneuver_groups_count,
            s.maneuvers_count,
            s.events_count,
            s.actions_count
        ),
        (1, 0, 1, 2, 1, 1, 1, 1, 1, 1)
    );
    assert_eq!(s.unique_actors, ["Ego", "Truck"]);
    let init: Vec<(&str, &str, Option<&str>, Option<&str>)> = s
        .initialization_details
        .iter()
        .map(|i| {
            (
                i.entity_name.as_str(),
                i.action_type.as_str(),
                i.position_info.as_deref(),
                i.speed_info.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        init,
        [
            (
                "Ego",
                "TeleportAction",
                Some("WorldPosition (X: 0, Y: 0)"),
                None
            ),
            (
                "Ego",
                "LongitudinalAction",
                None,
                Some("Absolute $EgoSpeed")
            )
        ]
    );
    let act = &s.act_details[0];
    assert_eq!(s.act_details.len(), 1);
    assert_eq!(act.act_name, "Overtake");
    assert_eq!(
        (
            act.maneuver_group_count,
            act.maneuver_count,
            act.event_count,
            act.action_count
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(act.actors, ["Ego", "Truck"]);

    let p = &a.parameter_info;
    assert_eq!(p.total_parameters, 3);
    let params: Vec<(&str, &str, &str)> = p
        .parameters
        .iter()
        .map(|p| (p.name.as_str(), p.value.as_str(), p.parameter_type.as_str()))
        .collect();
    assert_eq!(
        params,
        [
            ("CatalogDir", "catalogs", "String"),
            ("EgoSpeed", "25", "Double"),
            ("Lane", "2", "Int"),
        ]
    );

    let c = &a.catalog_info;
    assert!(c.has_catalog_locations && c.vehicle_catalog && c.controller_catalog);
    assert!(
        !(c.pedestrian_catalog
            || c.misc_object_catalog
            || c.environment_catalog
            || c.maneuver_catalog
            || c.trajectory_catalog
            || c.route_catalog)
    );

    // `${$Lane * 10}` resolves; `${$Missing + 1}` names a parameter that is not declared.
    let x = a.expression_analysis.as_ref().unwrap();
    assert_eq!(
        (
            x.expressions_found,
            x.expressions_resolved,
            x.expressions_failed
        ),
        (2, 1, 1)
    );
    // The failure comes first.
    assert_eq!(x.resolution_examples.len(), 2);
    assert_eq!(x.resolution_examples[0].original, "${$Missing + 1}");
    assert!(x.resolution_examples[0].resolved.contains("Missing"));
    assert_eq!(x.resolution_examples[1].original, "${$Lane * 10}");
    assert_eq!(x.resolution_examples[1].resolved, "20");
    assert_eq!(
        x.resolution_examples[1].location,
        "/OpenSCENARIO/Entities/ScenarioObject[@name='Truck']/Vehicle[@name='${$Lane * 10}']/@name"
    );

    let r = a.catalog_resolution.as_ref().unwrap();
    assert_eq!(
        (
            r.resolution_attempts,
            r.resolution_successes,
            r.resolution_failures
        ),
        (3, 2, 1)
    );

    // The entity entry: the directory comes from `$CatalogDir`, and the reference assigns
    // `Length`, so the length is 4.8 and not the catalog default 4.5.
    let ego = &r.resolution_results[0];
    assert_eq!(
        (
            ego.entity_name.as_str(),
            ego.catalog_name.as_str(),
            ego.entry_name.as_str(),
            ego.resolution_type.as_str(),
            ego.success
        ),
        ("Ego", "AnalysisVehicles", "sedan", "entity", true)
    );
    assert_eq!(ego.error_message, None);
    assert!(ego
        .catalog_file_path
        .as_deref()
        .unwrap()
        .ends_with("catalogs/vehicles.xosc"));
    let sedan = ego.resolved_entity.as_ref().unwrap();
    assert_eq!(
        (
            sedan.entity_type.as_str(),
            sedan.name.as_str(),
            sedan.category.as_deref()
        ),
        ("Vehicle", "sedan", Some("car"))
    );
    assert_eq!(sedan.mass, Some(1450.0));
    let bb = sedan.bounding_box.as_ref().unwrap();
    assert_eq!((bb.length, bb.width, bb.height), (4.8, 1.9, 1.4));
    let v = sedan.vehicle_info.as_ref().unwrap();
    assert_eq!(v.vehicle_category, "car");
    assert_eq!(v.axle_count, 3);
    assert_eq!(
        (v.max_speed, v.max_acceleration, v.max_deceleration),
        (Some(60.0), Some(4.0), Some(9.0))
    );
    assert!(sedan.pedestrian_info.is_none());

    // The controller entry of Ego's ObjectController.
    let driver = &r.resolution_results[1];
    assert_eq!(
        (
            driver.entity_name.as_str(),
            driver.catalog_name.as_str(),
            driver.entry_name.as_str(),
            driver.resolution_type.as_str(),
            driver.success
        ),
        ("Ego", "AnalysisControllers", "driver", "controller", true)
    );
    let props = driver.resolved_entity.as_ref().unwrap();
    assert_eq!(
        (
            props.entity_type.as_str(),
            props.name.as_str(),
            props.category.as_deref()
        ),
        ("Controller", "driver", Some("movement"))
    );

    // The entry that is in no catalog is a value in the result, not an error.
    let ghost = &r.resolution_results[2];
    assert_eq!(
        (ghost.entity_name.as_str(), ghost.entry_name.as_str()),
        ("Ghost", "hovercraft")
    );
    assert!(!ghost.success);
    assert!(ghost.resolved_entity.is_none() && ghost.catalog_file_path.is_none());
    let message = ghost.error_message.as_deref().unwrap();
    assert!(
        message.contains("AnalysisVehicles") && message.contains("hovercraft"),
        "{message}"
    );

    assert!(a.parameter_variation_analysis.is_none());
}

fn check_variation(a: &ScenarioAnalysis) {
    assert_eq!(a.document_type, "ParameterVariation");
    assert_eq!(
        a.header_info.description,
        "Analysis fixture: parameter variation"
    );
    assert!(a.storyboard_summary.is_none());
    assert!(a.expression_analysis.is_none());
    assert!(a.catalog_resolution.is_none());

    let pv = a.parameter_variation_analysis.as_ref().unwrap();
    let scenario = &pv.referenced_scenario;
    assert_eq!(scenario.filepath, "scenario.xosc");
    assert!(scenario
        .resolved_path
        .ends_with("tests/data/analysis/scenario.xosc"));
    assert!(scenario.loaded_successfully);
    assert_eq!(scenario.error_message, None);
    assert_eq!(scenario.author, "openscenario-rs");
    assert_eq!(scenario.entities_count, 5);
    assert_eq!(
        scenario.template_parameters,
        ["CatalogDir", "EgoSpeed", "Lane"]
    );

    let d = pv.deterministic_analysis.as_ref().unwrap();
    assert_eq!(d.multi_distributions_count, 1);
    assert_eq!(d.single_distributions.len(), 2);

    let set = &d.single_distributions[0];
    assert_eq!(
        (
            set.parameter_name.as_str(),
            set.distribution_type.as_str(),
            set.value_count
        ),
        ("EgoSpeed", "ValueSet", 4)
    );
    assert_eq!(set.sample_values, ["20", "25", "30"]);
    assert!(set.range_info.is_none());

    // 10, 15 and 20 are in [10, 22] with step 5; 25 is not.
    let range = &d.single_distributions[1];
    assert_eq!(
        (
            range.parameter_name.as_str(),
            range.distribution_type.as_str(),
            range.value_count
        ),
        ("Lane", "Range", 3)
    );
    let info = range.range_info.as_ref().unwrap();
    assert_eq!(
        (
            info.lower_limit.as_str(),
            info.upper_limit.as_str(),
            info.step_width.as_str(),
            info.calculated_count
        ),
        ("10", "22", "5", 3)
    );

    assert_eq!(d.total_combinations, 12);
    assert_eq!(pv.total_parameters, 2);
    assert_eq!(pv.estimated_combinations, 12);
    assert!(pv.stochastic_analysis.is_none());
}

/// Rows of `(group, name, type, trigger value)` for a list of conditions.
fn conditions(list: &[ConditionAnalysis]) -> Vec<(usize, &str, &str, Option<&str>)> {
    list.iter()
        .map(|c| {
            (
                c.condition_group,
                c.condition_name.as_str(),
                c.condition_type.as_str(),
                c.trigger_value.as_deref(),
            )
        })
        .collect()
}

fn check_storyboard(a: &ScenarioAnalysis) {
    let s = a.storyboard_summary.as_ref().unwrap();
    assert_eq!(
        (
            s.init_actions_count,
            s.init_global_actions,
            s.init_private_actions,
            s.init_private_action_count,
            s.stories_count,
            s.acts_count,
            s.maneuver_groups_count,
            s.maneuvers_count,
            s.events_count,
            s.actions_count
        ),
        (3, 1, 2, 5, 2, 3, 4, 4, 4, 4)
    );
    assert!(format_text(a).contains("Initialization Actions: 1 global, 5 private in 2 entities\n"));

    // Init: one entry for each `Private`, with every action of it, in document order.
    let init = &s.detailed_init.entity_initializations;
    let rows: Vec<_> = init
        .iter()
        .map(|e| {
            let position = e.position_info.as_ref().unwrap();
            let speed = e.speed_info.as_ref().unwrap();
            (
                e.entity_name.as_str(),
                position.position_type.as_str(),
                position.coordinates.as_deref(),
                position.heading.as_deref(),
                speed.speed_type.as_str(),
                speed.speed_value.as_str(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "Ego",
                "LanePosition",
                Some("Road: R1, Lane: -1, S: 10"),
                Some("0.1"),
                "Absolute",
                "$EgoSpeed"
            ),
            (
                "Lead",
                "WorldPosition",
                Some("X: 50, Y: -1.5"),
                Some("0"),
                "Relative",
                "-5 (relative to Ego)"
            ),
        ]
    );
    let actions: Vec<Vec<(&str, &str)>> = init
        .iter()
        .map(|e| {
            e.actions
                .iter()
                .map(|x| (x.action_type.as_str(), x.action_category.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(
        actions,
        [
            vec![
                ("TeleportAction", "Movement"),
                ("LongitudinalAction", "Movement")
            ],
            vec![
                ("TeleportAction", "Movement"),
                ("LongitudinalAction", "Movement"),
                ("VisibilityAction", "Appearance")
            ],
        ]
    );
    let env = s.detailed_init.environment_setup.as_ref().unwrap();
    assert_eq!(env.time_of_day.as_deref(), Some("2026-06-01T12:00:00"));
    assert!(env.weather_description.is_none());
    assert_eq!(
        env.road_conditions.as_deref(),
        Some("frictionScaleFactor 1")
    );

    // Acts of all stories, in document order; the execution order starts again in each story.
    let acts = &s.detailed_acts;
    let names: Vec<(&str, &str, u32)> = acts
        .iter()
        .map(|x| {
            (
                x.story_name.as_str(),
                x.act_name.as_str(),
                x.execution_order,
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            ("Main", "Approach", 1),
            ("Main", "Brake", 2),
            ("Side", "Fade", 1)
        ]
    );
    assert_eq!(
        conditions(&acts[0].start_conditions),
        [(
            0,
            "AtStart",
            "SimulationTimeCondition",
            Some("greaterThan 0")
        )]
    );
    assert!(acts[0].stop_conditions.is_empty());
    // Two condition groups: the trigger fires when one of them is true.
    assert_eq!(
        conditions(&acts[1].start_conditions),
        [
            (
                0,
                "ApproachDone",
                "StoryboardElementStateCondition",
                Some("act Approach endTransition")
            ),
            (
                1,
                "Timeout",
                "SimulationTimeCondition",
                Some("greaterThan 30")
            ),
        ]
    );
    assert_eq!(
        conditions(&acts[1].stop_conditions),
        [(
            0,
            "LateEnough",
            "SimulationTimeCondition",
            Some("greaterThan 60")
        )]
    );
    assert!(acts[2].start_conditions.is_empty());

    let groups: Vec<(&str, &[String], Option<u32>)> = acts[0]
        .maneuver_groups
        .iter()
        .map(|g| {
            (
                g.group_name.as_str(),
                g.actors.as_slice(),
                g.maximum_execution_count,
            )
        })
        .collect();
    assert_eq!(
        groups,
        [
            ("ApproachGroup", &["Ego".to_string()][..], Some(1)),
            (
                "LeadGroup",
                &["Lead".to_string(), "Ego".to_string()][..],
                Some(2)
            ),
        ]
    );
    let lane_change = &acts[0].maneuver_groups[0].maneuvers[0];
    assert_eq!(lane_change.maneuver_name, "ChangeLane");
    let event = &lane_change.events[0];
    assert_eq!(
        (event.event_name.as_str(), event.priority.as_str()),
        ("LaneChange", "override")
    );
    assert_eq!(
        conditions(&event.start_conditions),
        [(0, "EgoFastEnough", "SpeedCondition", None)]
    );
    let event_actions = |e: &DetailedEventAnalysis| -> Vec<(String, String, String)> {
        e.actions
            .iter()
            .map(|x| {
                (
                    x.action_name.clone(),
                    x.action_type.clone(),
                    x.action_category.clone(),
                )
            })
            .collect()
    };
    assert_eq!(
        event_actions(event),
        [(
            "LaneChangeLeft".into(),
            "LateralAction".into(),
            "Movement".into()
        )]
    );
    let honk = &acts[0].maneuver_groups[1].maneuvers[0].events[0];
    assert_eq!(honk.priority, "parallel");
    assert!(honk.start_conditions.is_empty());
    assert_eq!(
        event_actions(honk),
        [(
            "HonkCommand".into(),
            "UserDefinedAction".into(),
            "Custom".into()
        )]
    );

    // Execution flow: story, act, maneuver group, maneuver and event, depth first.
    let flow: Vec<(u32, &str)> = s
        .execution_flow
        .iter()
        .map(|f| (f.level, f.step_name.as_str()))
        .collect();
    assert_eq!(
        flow,
        [
            (0, "Main"),
            (1, "Approach"),
            (2, "ApproachGroup"),
            (3, "ChangeLane"),
            (4, "LaneChange"),
            (2, "LeadGroup"),
            (3, "Signal"),
            (4, "Honk"),
            (1, "Brake"),
            (2, "BrakeGroup"),
            (3, "HardBrake"),
            (4, "Stop"),
            (0, "Side"),
            (1, "Fade"),
            (2, "FadeGroup"),
            (3, "Hide"),
            (4, "Vanish"),
        ]
    );
    assert_eq!(
        s.execution_flow[5].description,
        "ManeuverGroup with 1 maneuvers for 2 actors"
    );

    // Timeline: one step for each act, numbered over all stories; each actor once.
    let timeline: Vec<(u32, &str, &str, &[String])> = s
        .timeline
        .iter()
        .map(|t| {
            (
                t.step_order,
                t.step_name.as_str(),
                t.step_type.as_str(),
                t.actors_involved.as_slice(),
            )
        })
        .collect();
    assert_eq!(
        timeline,
        [
            (
                1,
                "Approach",
                "Act",
                &["Ego".to_string(), "Lead".to_string()][..]
            ),
            (2, "Brake", "Act", &["Lead".to_string()][..]),
            (3, "Fade", "Act", &["Lead".to_string()][..]),
        ]
    );
}

fn check_maneuvers(a: &ScenarioAnalysis) {
    let s = a.storyboard_summary.as_ref().unwrap();
    assert_eq!(
        (
            s.maneuver_groups_count,
            s.maneuvers_count,
            s.events_count,
            s.actions_count
        ),
        (1, 2, 3, 3)
    );
    assert_eq!(s.act_details[0].maneuver_count, 2);

    let group = &s.detailed_acts[0].maneuver_groups[0];
    let maneuvers: Vec<(&str, Vec<&str>)> = group
        .maneuvers
        .iter()
        .map(|m| {
            (
                m.maneuver_name.as_str(),
                m.events.iter().map(|e| e.event_name.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        maneuvers,
        [
            ("cutIn", vec!["Merge", "Settle"]),
            ("Honk", vec!["HonkOnce"])
        ]
    );

    let flow: Vec<(&str, u32, &str)> = s
        .execution_flow
        .iter()
        .map(|f| (f.step_name.as_str(), f.level, f.description.as_str()))
        .collect();
    assert_eq!(
        flow[2..],
        [
            ("Mixed", 2, "ManeuverGroup with 2 maneuvers for 1 actors"),
            ("cutIn", 3, "Maneuver with 2 events"),
            ("Merge", 4, "Event with 1 actions"),
            ("Settle", 4, "Event with 1 actions"),
            ("Honk", 3, "Maneuver with 1 events"),
            ("HonkOnce", 4, "Event with 1 actions"),
        ]
    );

    let resolution = a.catalog_resolution.as_ref().unwrap();
    assert_eq!(
        (
            resolution.resolution_attempts,
            resolution.resolution_successes,
            resolution.resolution_failures
        ),
        (2, 1, 1)
    );
    let results: Vec<_> = resolution
        .resolution_results
        .iter()
        .map(|r| {
            (
                r.entity_name.as_str(),
                r.resolution_type.as_str(),
                r.entry_name.as_str(),
                r.success,
            )
        })
        .collect();
    assert_eq!(
        results,
        [
            ("Mixed", "maneuver", "cutIn", true),
            ("Mixed", "maneuver", "missing", false)
        ]
    );
    assert!(resolution.resolution_results[0]
        .catalog_file_path
        .as_deref()
        .unwrap()
        .ends_with("maneuvers.xosc"));
    assert!(resolution.resolution_results[1]
        .error_message
        .as_deref()
        .unwrap()
        .contains("missing"));
}

/// Every `${...}` attribute counts, not only names. `Target` is declared in the story, so it
/// resolves inside the story and fails in the stop trigger of the storyboard.
fn check_expressions(a: &ScenarioAnalysis) {
    let x = a.expression_analysis.as_ref().unwrap();
    assert_eq!(
        (
            x.expressions_found,
            x.expressions_resolved,
            x.expressions_failed
        ),
        (6, 5, 1)
    );

    // At most five examples: the failure first, then the successes in document order, so
    // the sixth expression (`${$Target / 10}`) has no example.
    let init = "/OpenSCENARIO/Storyboard/Init/Actions/Private/PrivateAction";
    let story = "/OpenSCENARIO/Storyboard/Story[@name='Main']/Act[@name='Go']\
                 /ManeuverGroup[@name='EgoGroup']/Maneuver[@name='Faster']/Event[@name='SpeedUp']\
                 /Action[@name='SpeedUpAction']/PrivateAction";
    let examples: Vec<(&str, &str, &str)> = x
        .resolution_examples
        .iter()
        .map(|e| {
            (
                e.original.as_str(),
                e.resolved.as_str(),
                e.location.as_str(),
            )
        })
        .collect();
    assert_eq!(examples.len(), 5);
    assert_eq!(
        (examples[0].0, examples[0].2),
        (
            "${$Target + 1}",
            "/OpenSCENARIO/Storyboard/StopTrigger/ConditionGroup/Condition[@name='End']\
             /ByValueCondition/SimulationTimeCondition/@value"
        )
    );
    assert!(examples[0].1.contains("Target"), "{}", examples[0].1);
    assert_eq!(
        examples[1..],
        [
            (
                "${$Gap * 2}",
                "10",
                &*format!("{init}/TeleportAction/Position/WorldPosition/@x")
            ),
            (
                "${$Gap / 2}",
                "2.5",
                &*format!("{init}/LongitudinalAction/SpeedAction/SpeedActionDynamics/@value")
            ),
            (
                "${$Speed + 5}",
                "25",
                &*format!(
                    "{init}/LongitudinalAction/SpeedAction/SpeedActionTarget/AbsoluteTargetSpeed/@value"
                )
            ),
            (
                "${$Target * 2}",
                "60",
                &*format!(
                    "{story}/LongitudinalAction/SpeedAction/SpeedActionTarget/AbsoluteTargetSpeed/@value"
                )
            ),
        ]
    );
}

/// A constraint value sees all declarations of its `ParameterDeclarations`, also the ones
/// after its own declaration.
fn check_constraints(a: &ScenarioAnalysis) {
    let x = a.expression_analysis.as_ref().unwrap();
    assert_eq!(
        (
            x.expressions_found,
            x.expressions_resolved,
            x.expressions_failed
        ),
        (1, 1, 0)
    );
    let example = &x.resolution_examples[0];
    assert_eq!(
        (
            example.original.as_str(),
            example.resolved.as_str(),
            example.location.as_str()
        ),
        (
            "${$Limit * 2}",
            "100",
            "/OpenSCENARIO/ParameterDeclarations/ParameterDeclaration[@name='Speed']\
             /ConstraintGroup/ValueConstraint/@value"
        )
    );
}

/// A fixture name and the assertions on its analysis.
type Row = (&'static str, fn(&ScenarioAnalysis));

#[test]
fn analysis_reports_the_values_of_each_fixture() {
    let rows: [Row; 6] = [
        ("scenario.xosc", check_scenario),
        ("variation.xosc", check_variation),
        ("storyboard.xosc", check_storyboard),
        ("maneuvers.xosc", check_maneuvers),
        ("expressions.xosc", check_expressions),
        ("constraints.xosc", check_constraints),
    ];
    for (name, check) in rows {
        let analysis =
            analyze_file(&fixture(name)).unwrap_or_else(|e| panic!("{name} does not analyze: {e}"));
        check(&analysis);
    }
}

/// Munin's web API reads these keys from the JSON of `ScenarioAnalysis`.
#[test]
fn analysis_json_has_the_top_level_keys_that_munin_reads() {
    let analysis = analyze_file(&fixture("scenario.xosc")).unwrap();
    let json = serde_json::to_value(&analysis).unwrap();
    let mut keys: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "catalog_info",
            "catalog_resolution",
            "document_type",
            "entity_summary",
            "expression_analysis",
            "header_info",
            "parameter_info",
            "parameter_variation_analysis",
            "storyboard_summary",
        ]
    );
}

/// A fixture name and the lines of its text report, in the order they must appear.
/// Each section heading is followed by one value that only this fixture gives.
type TextRow = (&'static str, &'static [&'static str]);

#[test]
fn text_report_has_the_sections_and_values_of_each_fixture_in_order() {
    let rows: [TextRow; 4] = [
        (
            "scenario.xosc",
            &[
                "DOCUMENT OVERVIEW",
                "Description: Analysis fixture: catalog references, parameters and expressions",
                "ENTITY ANALYSIS",
                "Catalog: AnalysisVehicles/sedan",
                "PARAMETER ANALYSIS",
                "[3] Lane\n      Value: 2",
                "STORYBOARD SUMMARY",
                "private in 1 entity\n",
                "Actors: Ego, Truck",
                "CATALOG INFORMATION",
                "Controller Catalog: true",
                "EXPRESSION RESOLUTION ANALYSIS",
                "${$Lane * 10} → 20",
                "CATALOG RESOLUTION ANALYSIS",
                "Bounding Box: 4.80m × 1.90m × 1.40m (L×W×H)",
                "INITIALIZATION DETAILS",
                "Speed: Absolute $EgoSpeed",
                "ACT DETAILS",
                "Act \"Overtake\" (story \"Story\", order 1)",
                "EXECUTION FLOW",
                "SpeedUp - Event with 1 actions",
                "TIMELINE",
                "[1] Act: Overtake (Actors: Ego, Truck)",
            ],
        ),
        (
            "variation.xosc",
            &[
                "DOCUMENT OVERVIEW",
                "Document Type: ParameterVariation",
                "ENTITY ANALYSIS",
                "Total Entities: 0",
                "CATALOG INFORMATION",
                "Has Catalog Locations: false",
                "PARAMETER VARIATION ANALYSIS",
                "Estimated Combinations: 12",
                "Sample Values: 20, 25, 30",
                "Range: 10 to 22 (step: 5)",
            ],
        ),
        (
            "storyboard.xosc",
            &[
                "DOCUMENT OVERVIEW",
                "Description: Analysis fixture: init, acts, triggers and timeline",
                "ENTITY ANALYSIS",
                "[2] Lead (Vehicle)",
                "PARAMETER ANALYSIS",
                "[1] EgoSpeed\n      Value: 20",
                "STORYBOARD SUMMARY",
                "[3] Fade",
                "CATALOG INFORMATION",
                "EXPRESSION RESOLUTION ANALYSIS",
                "Expressions Found: 0",
                "INITIALIZATION DETAILS",
                "Position: LanePosition (Road: R1, Lane: -1, S: 10)",
                "Time of Day: 2026-06-01T12:00:00",
                "Weather: none\n",
                "Road Conditions: frictionScaleFactor 1\n",
                "ACT DETAILS",
                "Act \"Brake\" (story \"Main\", order 2)",
                "[group 1] Timeout (SimulationTimeCondition): greaterThan 30",
                "EXECUTION FLOW",
                "Side - Story with 1 acts",
                "TIMELINE",
                "[3] Act: Fade (Actors: Lead)",
            ],
        ),
        (
            "maneuvers.xosc",
            &[
                "DOCUMENT OVERVIEW",
                "Description: Analysis fixture: maneuvers from a catalog",
                "ENTITY ANALYSIS",
                "STORYBOARD SUMMARY",
                "[1] CutInAct",
                "CATALOG INFORMATION",
                "CATALOG RESOLUTION ANALYSIS",
                "✗ Entity: Mixed (Catalog: AnalysisManeuvers/missing)",
                "ACT DETAILS",
                "Maneuver \"cutIn\"",
                "EXECUTION FLOW",
                "Honk - Maneuver with 1 events",
                "TIMELINE",
                "[1] Act: CutInAct (Actors: Ego)",
            ],
        ),
    ];
    for (name, expected) in rows {
        let analysis =
            analyze_file(&fixture(name)).unwrap_or_else(|e| panic!("{name} does not analyze: {e}"));
        let text = format_text(&analysis);
        let mut from = 0;
        for needle in expected {
            match text[from..].find(needle) {
                Some(at) => from += at + needle.len(),
                None => panic!("{name}: `{needle}` is missing after byte {from} of:\n{text}"),
            }
        }
    }
}

#[test]
fn environment_text_names_the_schema_attributes_of_weather_and_road_condition() {
    let xml = std::fs::read_to_string(fixture("storyboard.xosc"))
        .unwrap()
        .replace(
            r#"<RoadCondition frictionScaleFactor="1"/>"#,
            r#"<Weather temperature="20"><Sun azimuth="0.5" elevation="1"/><Precipitation precipitationType="rain" precipitationIntensity="2"/></Weather>
              <RoadCondition frictionScaleFactor="0.8" wetness="moist"/>"#,
        );
    let document = openscenario_rs::parse_from_str(&xml).unwrap();
    let analysis = openscenario_rs::analysis::analyze(&document, Path::new("."));
    let env = analysis
        .storyboard_summary
        .unwrap()
        .detailed_init
        .environment_setup
        .unwrap();
    assert_eq!(
        env.weather_description.as_deref(),
        Some("temperature 20, Sun (azimuth 0.5, elevation 1), Precipitation (precipitationType rain, precipitationIntensity 2)")
    );
    assert_eq!(
        env.road_conditions.as_deref(),
        Some("frictionScaleFactor 0.8, wetness moist")
    );
}
