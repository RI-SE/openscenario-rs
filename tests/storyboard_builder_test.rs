//! `StoryboardBuilder`'s stop-trigger shortcuts and the fluent init-action chain, checked on the
//! document `ScenarioBuilder::build` returns, and the init-action builders' convenience methods.

#![cfg(feature = "builder")]

use openscenario_rs::builder::scenario::{HasEntities, ScenarioBuilder};
use openscenario_rs::builder::{GlobalActionBuilder, InitActionBuilder, PrivateActionBuilder};
use openscenario_rs::types::catalogs::locations::CatalogLocations;
use openscenario_rs::types::positions::{Position, WorldPosition};
use openscenario_rs::types::road::RoadNetwork;

fn with_entities(name: &str) -> ScenarioBuilder<HasEntities> {
    ScenarioBuilder::new()
        .with_header(name, "TestAuthor")
        // Both are required of a scenario document by the XSD.
        .with_catalog_locations(CatalogLocations::default())
        .with_road_network(RoadNetwork::default())
        .with_entities()
}

fn stop_trigger_xml(scenario: &openscenario_rs::types::OpenScenario) -> String {
    let trigger = scenario
        .storyboard
        .as_ref()
        .expect("storyboard")
        .stop_trigger
        .as_ref()
        .expect("the shortcut sets the storyboard's StopTrigger");
    quick_xml::se::to_string_with_root("StopTrigger", trigger).expect("serialize")
}

/// XSD `Condition` (`:953`), `ByValueCondition`, `SimulationTimeCondition` (`:2039`).
#[test]
fn stop_after_time_sets_a_simulation_time_stop_trigger() {
    let scenario = with_entities("StopAfterTime")
        .create_storyboard()
        .stop_after_time(30.0)
        .unwrap()
        .finish()
        .build()
        .unwrap();

    assert_eq!(
        stop_trigger_xml(&scenario),
        concat!(
            r#"<StopTrigger><ConditionGroup>"#,
            r#"<Condition name="TimeCondition" conditionEdge="rising" delay="0">"#,
            r#"<ByValueCondition><SimulationTimeCondition value="30" rule="greaterThan"/></ByValueCondition>"#,
            r#"</Condition></ConditionGroup></StopTrigger>"#,
        )
    );
}

/// XSD `ByEntityCondition` (`:825`), `TriggeringEntities` (`:2400`) and `DistanceCondition`
/// (`:1072`). `ReachPositionCondition` is deprecated since 1.2 in favour of `DistanceCondition`,
/// so the shortcut writes a reference-point distance to the position, `lessOrEqual` a 1 m
/// tolerance (the old default), the tolerance circle being closed.
#[test]
fn stop_when_entity_reaches_sets_a_distance_stop_trigger() {
    let position = Position::world(WorldPosition::with_full_orientation(
        500.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ));
    let scenario = with_entities("StopWhenReached")
        .add_vehicle("ego", |vehicle| vehicle.car())
        .create_storyboard()
        .stop_when_entity_reaches("ego", position)
        .unwrap()
        .finish()
        .build()
        .unwrap();

    assert_eq!(
        stop_trigger_xml(&scenario),
        concat!(
            r#"<StopTrigger><ConditionGroup>"#,
            r#"<Condition name="DistanceCondition" conditionEdge="rising" delay="0">"#,
            r#"<ByEntityCondition>"#,
            r#"<TriggeringEntities triggeringEntitiesRule="any"><EntityRef entityRef="ego"/></TriggeringEntities>"#,
            r#"<EntityCondition><DistanceCondition value="1" freespace="false" rule="lessOrEqual" relativeDistanceType="euclidianDistance">"#,
            r#"<Position><WorldPosition x="500" y="0" z="0" h="0" p="0" r="0"/></Position>"#,
            r#"</DistanceCondition></EntityCondition>"#,
            r#"</ByEntityCondition></Condition></ConditionGroup></StopTrigger>"#,
        )
    );
}

/// The fluent chain `create_init_actions` → `finish` → `stop_after_time` → `finish` keeps both
/// what the init chain added and the stop trigger.
#[test]
fn init_action_chain_and_stop_trigger_build_together() {
    let scenario = with_entities("Phase2ComprehensiveTest")
        // The init actions below teleport "ego", so the entity has to be declared.
        .add_vehicle("ego", |vehicle| vehicle.car())
        .create_storyboard()
        .create_init_actions()
        .add_global_environment_action("TestEnvironment")
        .add_teleport_action(
            "ego",
            Position::world(WorldPosition::with_full_orientation(
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            )),
        )
        .unwrap()
        .add_speed_action("ego", 15.0)
        .unwrap()
        .finish()
        .unwrap()
        .stop_after_time(60.0)
        .unwrap()
        .finish()
        .build()
        .expect("Comprehensive scenario should build successfully");

    let storyboard = scenario.storyboard.as_ref().unwrap();
    assert!(
        storyboard.stop_trigger.is_some(),
        "Stop trigger should be present"
    );

    let actions = &storyboard.init.actions;
    assert_eq!(actions.global_actions.len(), 1);
    assert_eq!(actions.private_actions.len(), 1);
    let ego = &actions.private_actions[0];
    assert_eq!(ego.entity_ref.as_literal().unwrap(), "ego");
    let kinds: Vec<&str> = ego
        .private_actions
        .iter()
        .map(|a| a.action_type())
        .collect();
    assert_eq!(kinds, ["TeleportAction", "LongitudinalAction"]);
}

fn private_xml(configure: impl FnOnce(PrivateActionBuilder) -> PrivateActionBuilder) -> String {
    let private = configure(InitActionBuilder::new().create_private_action("ego"))
        .build()
        .expect("at least one action was added");
    quick_xml::se::to_string_with_root("Private", &private).expect("serialize")
}

/// Each convenience method of `PrivateActionBuilder` that wraps an action builder writes that
/// action under `<Private entityRef>` (XSD `Private` :1773, `PrivateAction` :1766).
#[test]
fn private_action_builder_conveniences_write_their_action() {
    use openscenario_rs::types::enums::RouteStrategy;
    use openscenario_rs::types::routing::{Route, Waypoint};

    let world = |x: f64| {
        Position::world(WorldPosition::with_full_orientation(
            x, 2.0, 3.0, 0.0, 0.0, 0.0,
        ))
    };
    let route = Route::new(
        "R1",
        false,
        vec![
            Waypoint::world_position(0.0, 0.0, 0.0, RouteStrategy::Shortest),
            Waypoint::world_position(100.0, 0.0, 0.0, RouteStrategy::Shortest),
        ],
    )
    .unwrap();

    type Configure = Box<dyn FnOnce(PrivateActionBuilder) -> PrivateActionBuilder>;
    let cases: Vec<(&str, Configure, &str)> = vec![
        (
            "add_longitudinal_distance_action",
            Box::new(|b| b.add_longitudinal_distance_action("lead", 12.5)),
            r#"<LongitudinalAction><LongitudinalDistanceAction entityRef="lead" distance="12.5" freespace="false" continuous="false"/></LongitudinalAction>"#,
        ),
        (
            "add_speed_profile_action_direct",
            Box::new(|b| {
                b.add_speed_profile_action_direct(vec![(0.0, 1.0), (2.0, 5.0)])
                    .unwrap()
            }),
            r#"<LongitudinalAction><SpeedProfileAction followingMode="follow"><SpeedProfileEntry time="0" speed="1"/><SpeedProfileEntry time="2" speed="5"/></SpeedProfileAction></LongitudinalAction>"#,
        ),
        (
            "add_assign_route_catalog",
            Box::new(|b| b.add_assign_route_catalog("RouteCatalog", "EgoRoute")),
            r#"<RoutingAction><AssignRouteAction><CatalogReference catalogName="RouteCatalog" entryName="EgoRoute"/></AssignRouteAction></RoutingAction>"#,
        ),
        (
            "add_assign_route_action",
            Box::new(move |b| b.add_assign_route_action(route)),
            concat!(
                r#"<RoutingAction><AssignRouteAction><Route closed="false" name="R1">"#,
                r#"<Waypoint routeStrategy="shortest"><Position><WorldPosition x="0" y="0" z="0" h="0" p="0" r="0"/></Position></Waypoint>"#,
                r#"<Waypoint routeStrategy="shortest"><Position><WorldPosition x="100" y="0" z="0" h="0" p="0" r="0"/></Position></Waypoint>"#,
                r#"</Route></AssignRouteAction></RoutingAction>"#,
            ),
        ),
        (
            "add_synchronize_action",
            Box::new(move |b| b.add_synchronize_action("lead", world(1.0), world(7.0))),
            concat!(
                r#"<SynchronizeAction masterEntityRef="lead">"#,
                r#"<TargetPositionMaster><WorldPosition x="1" y="2" z="3" h="0" p="0" r="0"/></TargetPositionMaster>"#,
                r#"<TargetPosition><WorldPosition x="7" y="2" z="3" h="0" p="0" r="0"/></TargetPosition>"#,
                r#"</SynchronizeAction>"#,
            ),
        ),
        (
            "add_visibility_action",
            Box::new(|b| b.add_visibility_action(true, false, true)),
            r#"<VisibilityAction graphics="true" sensors="false" traffic="true"/>"#,
        ),
        (
            "make_visible",
            Box::new(|b| b.make_visible()),
            r#"<VisibilityAction graphics="true" sensors="true" traffic="true"/>"#,
        ),
        (
            "make_invisible",
            Box::new(|b| b.make_invisible()),
            r#"<VisibilityAction graphics="false" sensors="false" traffic="false"/>"#,
        ),
    ];
    for (label, configure, action_xml) in cases {
        assert_eq!(
            private_xml(configure),
            format!(
                r#"<Private entityRef="ego"><PrivateAction>{action_xml}</PrivateAction></Private>"#
            ),
            "{label}"
        );
    }
}

/// A speed profile that the action builder rejects (one entry, or entries out of time order)
/// is reported by `add_speed_profile_action_direct`. It does not leave the action out of the
/// `<Private>` it writes without a word.
#[test]
fn speed_profile_direct_reports_entries_the_action_builder_rejects() {
    let add = |entries: Vec<(f64, f64)>| {
        InitActionBuilder::new()
            .create_private_action("ego")
            .add_speed_profile_action_direct(entries)
    };
    for (label, entries, message) in [
        (
            "out of time order",
            vec![(2.0, 5.0), (0.0, 1.0)],
            "chronological order",
        ),
        ("one entry", vec![(0.0, 1.0)], "at least 2 entries"),
    ] {
        let error = match add(entries) {
            Ok(_) => panic!("{label}: the rejected profile was accepted"),
            Err(error) => error,
        };
        assert!(error.to_string().contains(message), "{label}: {error}");
    }
}

/// XSD `Private` requires one `PrivateAction`, so a private-action builder that collected none
/// reports it from `build` and from `finish` instead of writing `<Private entityRef="ego"/>`.
#[test]
fn private_action_builder_without_an_action_is_an_error() {
    let empty = || InitActionBuilder::new().create_private_action("ego");
    assert!(empty().build().is_err(), "build");
    assert!(empty().finish().is_err(), "finish");
}

/// `GlobalActionBuilder` writes the environment given as a value or by name, and `finish`
/// hands it to the init block (XSD `GlobalAction` :1282, `EnvironmentAction` :1180).
#[test]
fn global_action_builder_writes_the_environment_it_is_given() {
    use openscenario_rs::types::environment::Environment;

    let expected = r#"<GlobalAction><EnvironmentAction><Environment name="Rainy"/></EnvironmentAction></GlobalAction>"#;
    type Configure = fn(GlobalActionBuilder) -> GlobalActionBuilder;
    let builders: [(&str, Configure); 2] = [
        ("by value", |b| {
            b.add_environment_action(Environment::new("Rainy"))
        }),
        ("by name", |b| b.add_named_environment_action("Rainy")),
    ];
    for (label, configure) in builders {
        let global = configure(GlobalActionBuilder::new(InitActionBuilder::new()))
            .build()
            .unwrap();
        assert_eq!(
            quick_xml::se::to_string_with_root("GlobalAction", &global).unwrap(),
            expected,
            "build, {label}"
        );

        let init = configure(GlobalActionBuilder::new(InitActionBuilder::new()))
            .finish()
            .build()
            .unwrap();
        assert_eq!(init.actions.global_actions, [global], "finish, {label}");
    }
}
