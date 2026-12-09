#[cfg(feature = "builder")]
mod detached_builders_tests {
    use openscenario_rs::builder::storyboard::{DetachedActBuilder, DetachedManeuverBuilder};
    use openscenario_rs::builder::{ScenarioBuilder, StoryboardBuilder};

    use openscenario_rs::types::catalogs::locations::CatalogLocations;
    use openscenario_rs::types::road::RoadNetwork;
    #[test]
    fn test_detached_act_builder_creation() {
        // Test that DetachedActBuilder can be created and used without lifetime issues
        let scenario_builder = ScenarioBuilder::new()
            .with_header("Test", "Author")
            // Required of a scenario document by the XSD, even when empty.
            .with_catalog_locations(CatalogLocations::default())
            .with_road_network(RoadNetwork::default())
            .with_entities();

        let mut storyboard_builder = StoryboardBuilder::new(scenario_builder);
        let mut story_builder = storyboard_builder.add_story_simple("TestStory");

        // Create detached act builder - this should work without lifetime constraints
        let detached_act = story_builder.create_act("act1");

        // Test fluent chaining
        let detached_act =
            detached_act.with_start_trigger(openscenario_rs::types::scenario::triggers::Trigger {
                condition_groups: vec![],
            });

        // An act with no maneuver group is refused: XSD Act declares ManeuverGroup with
        // the default minOccurs="1". This used to succeed and attach an empty act.
        assert!(detached_act.attach_to(&mut story_builder).is_err());
    }

    #[test]
    fn test_detached_maneuver_builder_creation() {
        // Test that DetachedManeuverBuilder can be created and used
        let mut detached_act = DetachedActBuilder::new("act1");

        // Create detached maneuver builder
        let detached_maneuver = detached_act.create_maneuver("maneuver1", "vehicle1");

        // A maneuver with no event is refused: XSD Maneuver declares Event with the
        // default minOccurs="1".
        assert!(detached_maneuver
            .attach_to_detached(&mut detached_act)
            .is_err());
    }

    /// A speed event built on a detached maneuver, attached to a detached act, comes out of
    /// `DetachedActBuilder::build` with the name, trigger, target and actor it was given.
    #[test]
    fn test_perfect_fluent_chaining() {
        use openscenario_rs::types::actions::movement::SpeedActionTargetChoice;
        use openscenario_rs::types::basic::Value;
        use openscenario_rs::types::scenario::init::LongitudinalActionChoice;
        use openscenario_rs::types::scenario::story::{
            StoryActionChoice, StoryPrivateActionChoice,
        };
        use openscenario_rs::types::scenario::triggers::Trigger;

        let mut detached_act = DetachedActBuilder::new("act1");
        let mut detached_maneuver = DetachedManeuverBuilder::new("maneuver1", "vehicle1");

        detached_maneuver
            .create_speed_action()
            .named("speed_event")
            .to_speed(30.0)
            .with_trigger(Trigger {
                condition_groups: vec![],
            })
            .attach_to_detached(&mut detached_maneuver)
            .unwrap();
        detached_maneuver
            .attach_to_detached(&mut detached_act)
            .unwrap();

        let act = detached_act
            .build()
            .expect("one maneuver group satisfies Act");
        let group = &act.maneuver_groups[0];
        assert_eq!(
            group.actors.entity_refs[0].entity_ref,
            Value::literal("vehicle1".to_string())
        );
        let maneuver = &group.maneuvers[0];
        assert_eq!(maneuver.name.as_literal().unwrap(), "maneuver1");

        let event = &maneuver.events[0];
        assert_eq!(event.name.as_literal().unwrap(), "speed_event");
        assert_eq!(
            event.start_trigger,
            Some(Trigger {
                condition_groups: vec![]
            })
        );

        let StoryActionChoice::PrivateAction(private) = &event.actions[0].action else {
            panic!("expected a private action");
        };
        let StoryPrivateActionChoice::LongitudinalAction(longitudinal) = &private.action else {
            panic!("expected a LongitudinalAction");
        };
        let LongitudinalActionChoice::SpeedAction(speed) = &longitudinal.action else {
            panic!("expected a SpeedAction");
        };
        let SpeedActionTargetChoice::AbsoluteTargetSpeed(target) =
            &speed.speed_action_target.target
        else {
            panic!("expected an absolute target speed");
        };
        assert_eq!(target.value, Value::Literal(30.0));
    }

    /// `DetachedActBuilder::attach_to` puts the built act on the story, and the story reaches
    /// the document through `StoryBuilder::finish` and `StoryboardBuilder::finish` (XSD
    /// `Storyboard` :2112 → `Story` :2105 → `Act` :697 → `ManeuverGroup` → `Maneuver` → `Event`).
    #[test]
    fn detached_act_attached_to_story_reaches_the_document() {
        let scenario_builder = ScenarioBuilder::new()
            .with_header("Test", "Author")
            .with_catalog_locations(CatalogLocations::default())
            .with_road_network(RoadNetwork::default())
            .with_entities()
            .add_vehicle("vehicle1", |vehicle| vehicle.car());

        let mut storyboard_builder = StoryboardBuilder::new(scenario_builder);
        let mut story_builder = storyboard_builder.add_story_simple("TestStory");
        let mut detached_act = story_builder.create_act("act1");
        let mut detached_maneuver = detached_act.create_maneuver("maneuver1", "vehicle1");
        detached_maneuver
            .create_speed_action()
            .named("speed_event")
            .to_speed(30.0)
            .attach_to_detached(&mut detached_maneuver)
            .unwrap();
        detached_maneuver
            .attach_to_detached(&mut detached_act)
            .unwrap();
        detached_act.attach_to(&mut story_builder).unwrap();
        story_builder.finish().expect("the story holds one act");

        let scenario = storyboard_builder.finish().build().unwrap();
        let stories = &scenario.storyboard.as_ref().unwrap().stories;
        assert_eq!(stories.len(), 1);
        assert_eq!(stories[0].name.as_literal().unwrap(), "TestStory");
        let acts = stories[0].acts.as_slice();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].name.as_literal().unwrap(), "act1");
        let group = &acts[0].maneuver_groups.as_slice()[0];
        assert_eq!(group.maneuvers[0].name.as_literal().unwrap(), "maneuver1");
        assert_eq!(
            group.maneuvers[0].events[0].name.as_literal().unwrap(),
            "speed_event"
        );
    }
    /// A follow-trajectory event built on a detached maneuver carries its trajectory in the
    /// 1.3 `TrajectoryRef` child (XSD `FollowTrajectoryAction` :1244-1257), not in the
    /// `Trajectory` child the schema marks deprecated (:1246-1248).
    #[test]
    fn detached_follow_trajectory_event_writes_trajectory_ref() {
        use openscenario_rs::types::actions::movement::{
            RoutingActionChoice, Trajectory, TrajectoryRef,
        };
        use openscenario_rs::types::scenario::story::{
            StoryActionChoice, StoryPrivateActionChoice,
        };

        let trajectory: Trajectory = quick_xml::de::from_str(
            r#"<Trajectory name="T1" closed="false"><Shape><Polyline><Vertex time="0"><Position><WorldPosition x="0" y="0"/></Position></Vertex><Vertex time="1"><Position><WorldPosition x="5" y="0"/></Position></Vertex></Polyline></Shape></Trajectory>"#,
        )
        .unwrap();

        let event = DetachedManeuverBuilder::new("maneuver1", "vehicle1")
            .create_follow_trajectory_action()
            .with_trajectory(trajectory.clone())
            .following_mode_follow()
            .build()
            .unwrap();

        let StoryActionChoice::PrivateAction(private) = &event.actions[0].action else {
            panic!("expected a private action");
        };
        let StoryPrivateActionChoice::RoutingAction(routing) = &private.action else {
            panic!("expected a RoutingAction");
        };
        let RoutingActionChoice::FollowTrajectoryAction(follow) = &routing.routing_choice else {
            panic!("expected a FollowTrajectoryAction");
        };
        assert_eq!(
            follow.trajectory_ref,
            Some(TrajectoryRef::with_trajectory(trajectory))
        );
        assert!(follow.trajectory.is_none());
        assert!(follow.catalog_reference.is_none());
    }
}

/// The action-specific detached builders in `DetachedManeuverBuilder`'s family: what each writes
/// into the `Event` it attaches (XSD `Event` :1180 → `Action` :705 → `PrivateAction`).
#[cfg(feature = "builder")]
mod detached_event_contracts {
    use openscenario_rs::builder::storyboard::{
        DetachedAssignRouteActionBuilder, DetachedFollowTrajectoryActionBuilder,
        DetachedLongitudinalDistanceActionBuilder, DetachedManeuverBuilder,
        DetachedSpeedActionBuilder, DetachedSpeedProfileActionBuilder,
        DetachedSynchronizeActionBuilder, DetachedTeleportActionBuilder,
        DetachedVisibilityActionBuilder,
    };
    use openscenario_rs::builder::BuilderError;
    use openscenario_rs::types::actions::movement::{RoutingActionChoice, Trajectory};
    use openscenario_rs::types::basic::Value;
    use openscenario_rs::types::enums::FollowingMode;
    use openscenario_rs::types::positions::{Position, WorldPosition};
    use openscenario_rs::types::scenario::story::{
        Event, StoryActionChoice, StoryPrivateActionChoice,
    };
    use openscenario_rs::types::scenario::triggers::Trigger;

    /// What the detached builders give an event that has no `.with_trigger(..)`: a rising
    /// `SimulationTimeCondition` at 0 s, so the event starts at once.
    const IMMEDIATE_START_TRIGGER: &str = concat!(
        r#"<StartTrigger><ConditionGroup>"#,
        r#"<Condition name="TimeCondition" conditionEdge="rising" delay="0">"#,
        r#"<ByValueCondition><SimulationTimeCondition value="0" rule="greaterThan"/></ByValueCondition>"#,
        r#"</Condition></ConditionGroup></StartTrigger>"#,
    );

    const TRAJECTORY: &str = r#"<Trajectory name="T1" closed="false"><Shape><Polyline><Vertex time="0"><Position><WorldPosition x="0" y="0"/></Position></Vertex><Vertex time="1"><Position><WorldPosition x="5" y="0"/></Position></Vertex></Polyline></Shape></Trajectory>"#;

    fn trajectory() -> Trajectory {
        quick_xml::de::from_str(TRAJECTORY).unwrap()
    }

    fn world(x: f64) -> Position {
        Position::world(WorldPosition::with_full_orientation(
            x, 2.0, 3.0, 0.0, 0.0, 0.0,
        ))
    }

    fn event_xml(event: &Event) -> String {
        quick_xml::se::to_string_with_root("Event", event).expect("serialize")
    }

    /// Runs `attach_to_detached` for one configured builder and returns the one event that
    /// the maneuver then holds.
    macro_rules! attach_case {
        ($builder:ty, $configure:expr) => {{
            fn run(name: Option<&str>, trigger: Option<Trigger>) -> Event {
                let mut builder = <$builder>::new("ego");
                if let Some(name) = name {
                    builder = builder.named(name);
                }
                if let Some(trigger) = trigger {
                    builder = builder.with_trigger(trigger);
                }
                let configure: fn($builder) -> $builder = $configure;
                let mut maneuver = DetachedManeuverBuilder::new("m", "ego");
                configure(builder)
                    .attach_to_detached(&mut maneuver)
                    .expect("a fully configured builder attaches");
                let built = maneuver.build().expect("one event satisfies Maneuver");
                assert_eq!(built.events.len(), 1);
                built.events[0].clone()
            }
            run as fn(Option<&str>, Option<Trigger>) -> Event
        }};
    }

    struct Case {
        label: &'static str,
        run: fn(Option<&str>, Option<Trigger>) -> Event,
        default_event_name: &'static str,
        action_name: &'static str,
        /// The `<PrivateAction>` element the event carries.
        private_action: String,
    }

    fn cases() -> Vec<Case> {
        vec![
            Case {
                label: "speed",
                run: attach_case!(DetachedSpeedActionBuilder, |b| b.to_speed(30.0)),
                default_event_name: "SpeedEvent",
                action_name: "SpeedAction",
                private_action: concat!(
                    r#"<PrivateAction><LongitudinalAction><SpeedAction>"#,
                    r#"<SpeedActionDynamics dynamicsDimension="time" dynamicsShape="linear" value="1"/>"#,
                    r#"<SpeedActionTarget><AbsoluteTargetSpeed value="30"/></SpeedActionTarget>"#,
                    r#"</SpeedAction></LongitudinalAction></PrivateAction>"#,
                )
                .into(),
            },
            Case {
                label: "teleport",
                run: attach_case!(DetachedTeleportActionBuilder, |b| b
                    .to()
                    .world_position(1.0, 2.0, 3.0)),
                default_event_name: "TeleportEvent",
                action_name: "TeleportAction",
                private_action: concat!(
                    r#"<PrivateAction><TeleportAction><Position>"#,
                    r#"<WorldPosition x="1" y="2" z="3"/>"#,
                    r#"</Position></TeleportAction></PrivateAction>"#,
                )
                .into(),
            },
            Case {
                label: "longitudinal distance",
                run: attach_case!(DetachedLongitudinalDistanceActionBuilder, |b| b
                    .from_entity("lead")
                    .at_distance(12.5)),
                default_event_name: "LongitudinalDistanceEvent",
                action_name: "LongitudinalDistanceAction",
                private_action: concat!(
                    r#"<PrivateAction><LongitudinalAction>"#,
                    r#"<LongitudinalDistanceAction entityRef="lead" distance="12.5" freespace="false" continuous="false"/>"#,
                    r#"</LongitudinalAction></PrivateAction>"#,
                )
                .into(),
            },
            Case {
                label: "speed profile",
                run: attach_case!(DetachedSpeedProfileActionBuilder, |b| b
                    .add_entry_direct(0.0, 1.0)
                    .add_entry_direct(2.0, 5.0)),
                default_event_name: "SpeedProfileEvent",
                action_name: "SpeedProfileAction",
                private_action: concat!(
                    r#"<PrivateAction><LongitudinalAction>"#,
                    r#"<SpeedProfileAction entityRef="ego" followingMode="follow">"#,
                    r#"<SpeedProfileEntry time="0" speed="1"/><SpeedProfileEntry time="2" speed="5"/>"#,
                    r#"</SpeedProfileAction></LongitudinalAction></PrivateAction>"#,
                )
                .into(),
            },
            Case {
                label: "assign route",
                run: attach_case!(DetachedAssignRouteActionBuilder, |b| b
                    .with_catalog_route("RouteCatalog", "EgoRoute")),
                default_event_name: "AssignRouteEvent",
                action_name: "AssignRouteAction",
                private_action: concat!(
                    r#"<PrivateAction><RoutingAction><AssignRouteAction>"#,
                    r#"<CatalogReference catalogName="RouteCatalog" entryName="EgoRoute"/>"#,
                    r#"</AssignRouteAction></RoutingAction></PrivateAction>"#,
                )
                .into(),
            },
            Case {
                label: "synchronize",
                run: attach_case!(DetachedSynchronizeActionBuilder, |b| b
                    .with_master("lead")
                    .master_position(world(1.0))
                    .entity_position(world(7.0))),
                default_event_name: "SynchronizeEvent",
                action_name: "SynchronizeAction",
                private_action: concat!(
                    r#"<PrivateAction><SynchronizeAction masterEntityRef="lead">"#,
                    r#"<TargetPositionMaster><WorldPosition x="1" y="2" z="3" h="0" p="0" r="0"/></TargetPositionMaster>"#,
                    r#"<TargetPosition><WorldPosition x="7" y="2" z="3" h="0" p="0" r="0"/></TargetPosition>"#,
                    r#"</SynchronizeAction></PrivateAction>"#,
                )
                .into(),
            },
            Case {
                label: "visibility, graphics only off",
                run: attach_case!(DetachedVisibilityActionBuilder, |b| b.graphics(false)),
                default_event_name: "VisibilityEvent",
                action_name: "VisibilityAction",
                private_action: r#"<PrivateAction><VisibilityAction graphics="false" sensors="true" traffic="true"/></PrivateAction>"#.into(),
            },
            Case {
                label: "visibility, invisible",
                run: attach_case!(DetachedVisibilityActionBuilder, |b| b.invisible()),
                default_event_name: "VisibilityEvent",
                action_name: "VisibilityAction",
                private_action: r#"<PrivateAction><VisibilityAction graphics="false" sensors="false" traffic="false"/></PrivateAction>"#.into(),
            },
            Case {
                label: "visibility, visible after invisible",
                run: attach_case!(DetachedVisibilityActionBuilder, |b| b.invisible().visible()),
                default_event_name: "VisibilityEvent",
                action_name: "VisibilityAction",
                private_action: r#"<PrivateAction><VisibilityAction graphics="true" sensors="true" traffic="true"/></PrivateAction>"#.into(),
            },
        ]
    }

    /// With no name and no trigger given, each builder writes its own event name, the action
    /// it was configured for, and the start-at-once trigger.
    #[test]
    fn detached_builders_write_their_default_event() {
        for case in cases() {
            let event = (case.run)(None, None);
            let expected = format!(
                r#"<Event name="{}" priority="override"><Action name="{}">{}</Action>{}</Event>"#,
                case.default_event_name,
                case.action_name,
                case.private_action,
                IMMEDIATE_START_TRIGGER
            );
            assert_eq!(event_xml(&event), expected, "{}", case.label);
        }
    }

    /// `.named(..)` and `.with_trigger(..)` replace the event name and the start trigger, and
    /// only those.
    #[test]
    fn detached_builders_take_the_event_name_and_start_trigger_they_are_given() {
        let trigger = Trigger {
            condition_groups: vec![],
        };
        for case in cases() {
            let default = (case.run)(None, None);
            let event = (case.run)(Some("custom"), Some(trigger.clone()));
            assert_eq!(event.name.as_literal().unwrap(), "custom", "{}", case.label);
            assert_eq!(event.start_trigger, Some(trigger.clone()), "{}", case.label);
            assert_eq!(event.actions, default.actions, "{}", case.label);
        }
    }

    /// A detached builder that lacks a required input returns the error of the action builder
    /// under it, and leaves the maneuver without an event.
    #[test]
    fn detached_builders_report_missing_input_and_attach_nothing() {
        fn attach(
            build: impl FnOnce(&mut DetachedManeuverBuilder) -> Result<(), BuilderError>,
        ) -> (Result<(), BuilderError>, bool) {
            let mut maneuver = DetachedManeuverBuilder::new("m", "ego");
            let result = build(&mut maneuver);
            (result, maneuver.build().is_err())
        }

        type Attach = Box<dyn FnOnce(&mut DetachedManeuverBuilder) -> Result<(), BuilderError>>;
        let cases: Vec<(&str, Attach, &str)> = vec![
            (
                "speed without a target",
                Box::new(|m| DetachedSpeedActionBuilder::new("ego").attach_to_detached(m)),
                "Target speed is required",
            ),
            (
                "teleport without a position",
                Box::new(|m| DetachedTeleportActionBuilder::new("ego").attach_to_detached(m)),
                "Position is required",
            ),
            (
                "longitudinal distance without a target entity",
                Box::new(|m| {
                    DetachedLongitudinalDistanceActionBuilder::new("ego")
                        .at_distance(5.0)
                        .attach_to_detached(m)
                }),
                "Target entity is required",
            ),
            (
                "longitudinal distance without distance or time gap",
                Box::new(|m| {
                    DetachedLongitudinalDistanceActionBuilder::new("ego")
                        .from_entity("lead")
                        .attach_to_detached(m)
                }),
                "Either distance or time_gap must be specified",
            ),
            (
                "speed profile with one entry",
                Box::new(|m| {
                    DetachedSpeedProfileActionBuilder::new("ego")
                        .add_entry_direct(0.0, 1.0)
                        .attach_to_detached(m)
                }),
                "at least 2 entries",
            ),
            (
                "speed profile out of time order",
                Box::new(|m| {
                    DetachedSpeedProfileActionBuilder::new("ego")
                        .add_entry_direct(2.0, 1.0)
                        .add_entry_direct(1.0, 5.0)
                        .attach_to_detached(m)
                }),
                "chronological order",
            ),
            (
                "assign route without a route",
                Box::new(|m| DetachedAssignRouteActionBuilder::new("ego").attach_to_detached(m)),
                "Route reference is required",
            ),
            (
                "synchronize without a master",
                Box::new(|m| {
                    DetachedSynchronizeActionBuilder::new("ego")
                        .master_position(world(1.0))
                        .entity_position(world(2.0))
                        .attach_to_detached(m)
                }),
                "Master entity reference is required",
            ),
            (
                "follow trajectory without a trajectory",
                Box::new(|m| {
                    DetachedFollowTrajectoryActionBuilder::new("ego")
                        .following_mode_follow()
                        .attach_to_detached(m)
                }),
                "Trajectory is required",
            ),
            (
                "follow trajectory without a following mode",
                Box::new(|m| {
                    DetachedFollowTrajectoryActionBuilder::new("ego")
                        .with_trajectory(trajectory())
                        .attach_to_detached(m)
                }),
                "Following mode is required",
            ),
        ];
        for (label, build, expected) in cases {
            let (result, maneuver_still_empty) = attach(build);
            match result {
                Err(BuilderError::ValidationError { message, .. }) => {
                    assert!(message.contains(expected), "{label}: got `{message}`");
                }
                other => panic!("{label}: expected a validation error, got {other:?}"),
            }
            assert!(
                maneuver_still_empty,
                "{label}: the failed attach added an event"
            );
        }
    }

    /// `build()` and `attach_to_detached` are two copies of one conversion: both give the same
    /// event, for each of the three builders that have both.
    #[test]
    fn build_and_attach_give_the_same_event() {
        let name = Some("e");
        let attached = [
            (
                attach_case!(DetachedSpeedActionBuilder, |b| b.to_speed(30.0))(name, None),
                DetachedSpeedActionBuilder::new("ego")
                    .named("e")
                    .to_speed(30.0)
                    .build()
                    .unwrap(),
            ),
            (
                attach_case!(DetachedTeleportActionBuilder, |b| b
                    .to()
                    .world_position(1.0, 2.0, 3.0))(name, None),
                DetachedTeleportActionBuilder::new("ego")
                    .named("e")
                    .to()
                    .world_position(1.0, 2.0, 3.0)
                    .build()
                    .unwrap(),
            ),
            (
                attach_case!(DetachedFollowTrajectoryActionBuilder, |b| b
                    .with_trajectory(trajectory())
                    .following_mode_position()
                    .initial_distance_offset(2.5))(name, None),
                DetachedFollowTrajectoryActionBuilder::new("ego")
                    .named("e")
                    .with_trajectory(trajectory())
                    .following_mode_position()
                    .initial_distance_offset(2.5)
                    .build()
                    .unwrap(),
            ),
        ];
        for (from_attach, from_build) in attached {
            assert_eq!(from_attach, from_build);
        }
    }

    /// `following_mode_position` and `initial_distance_offset` reach the
    /// `FollowTrajectoryAction` (XSD :1244-1257, `TrajectoryFollowingMode` :2503).
    #[test]
    fn follow_trajectory_event_carries_the_following_mode_and_offset() {
        let event = attach_case!(DetachedFollowTrajectoryActionBuilder, |b| b
            .with_trajectory(trajectory())
            .following_mode_position()
            .initial_distance_offset(2.5))(None, None);
        let StoryActionChoice::PrivateAction(private) = &event.actions[0].action else {
            panic!("expected a private action");
        };
        let StoryPrivateActionChoice::RoutingAction(routing) = &private.action else {
            panic!("expected a RoutingAction");
        };
        let RoutingActionChoice::FollowTrajectoryAction(follow) = &routing.routing_choice else {
            panic!("expected a FollowTrajectoryAction");
        };
        assert_eq!(
            follow.trajectory_following_mode.following_mode,
            Value::Literal(FollowingMode::Position)
        );
        assert_eq!(follow.initial_distance_offset, Some(Value::Literal(2.5)));
        assert_eq!(event.name.as_literal().unwrap(), "FollowTrajectoryEvent");
        assert_eq!(
            event.actions[0].name.as_literal().unwrap(),
            "FollowTrajectoryAction"
        );
    }

    /// `with_time_trigger(t)` writes a rising `SimulationTimeCondition` at `t`;
    /// `start_immediately` is the same at 0 s. The speed and the follow-trajectory builder
    /// each have the pair.
    #[test]
    fn time_trigger_shortcuts_write_a_simulation_time_condition() {
        fn trigger_xml(trigger: &Option<Trigger>) -> String {
            quick_xml::se::to_string_with_root("StartTrigger", trigger.as_ref().unwrap()).unwrap()
        }
        fn expected(time: &str) -> String {
            IMMEDIATE_START_TRIGGER.replace(r#"value="0""#, &format!(r#"value="{time}""#))
        }

        let speed = |builder: DetachedSpeedActionBuilder| {
            let mut maneuver = DetachedManeuverBuilder::new("m", "ego");
            builder
                .to_speed(1.0)
                .attach_to_detached(&mut maneuver)
                .unwrap();
            maneuver.build().unwrap().events[0].start_trigger.clone()
        };
        let follow = |builder: DetachedFollowTrajectoryActionBuilder| {
            let mut maneuver = DetachedManeuverBuilder::new("m", "ego");
            builder
                .with_trajectory(trajectory())
                .following_mode_follow()
                .attach_to_detached(&mut maneuver)
                .unwrap();
            maneuver.build().unwrap().events[0].start_trigger.clone()
        };

        let new_speed = || DetachedSpeedActionBuilder::new("ego");
        let new_follow = || DetachedFollowTrajectoryActionBuilder::new("ego");
        assert_eq!(
            trigger_xml(&speed(new_speed().with_time_trigger(12.5).unwrap())),
            expected("12.5")
        );
        assert_eq!(
            trigger_xml(&speed(new_speed().start_immediately().unwrap())),
            expected("0")
        );
        assert_eq!(
            trigger_xml(&follow(new_follow().with_time_trigger(12.5).unwrap())),
            expected("12.5")
        );
        assert_eq!(
            trigger_xml(&follow(new_follow().start_immediately().unwrap())),
            expected("0")
        );
    }

    /// `add_speed_action` runs its closure on a speed builder and adds the event, or returns
    /// the closure's configuration error; `create_*` give builders that attach to the maneuver.
    #[test]
    fn maneuver_builder_adds_speed_events_and_creates_action_builders() {
        let maneuver = DetachedManeuverBuilder::new("m", "ego")
            .add_speed_action(|b| b.named("go").to_speed(9.0))
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(maneuver.name.as_literal().unwrap(), "m");
        assert_eq!(maneuver.events[0].name.as_literal().unwrap(), "go");
        assert!(event_xml(&maneuver.events[0]).contains(r#"<AbsoluteTargetSpeed value="9"/>"#));

        // The closure leaves the target speed out: the error comes back and no maneuver is built.
        assert!(DetachedManeuverBuilder::new("m", "ego")
            .add_speed_action(|b| b)
            .is_err());

        // The `create_*` builders attach to a maneuver and keep their default event names.
        let host = DetachedManeuverBuilder::new("m", "lead_vehicle");
        let mut target = DetachedManeuverBuilder::new("m", "lead_vehicle");
        host.create_speed_action()
            .to_speed(1.0)
            .attach_to_detached(&mut target)
            .unwrap();
        host.create_teleport_action()
            .to()
            .world_position(0.0, 0.0, 0.0)
            .attach_to_detached(&mut target)
            .unwrap();
        host.create_follow_trajectory_action()
            .with_trajectory(trajectory())
            .following_mode_follow()
            .attach_to_detached(&mut target)
            .unwrap();
        let built = target.build().unwrap();
        let names: Vec<&str> = built
            .events
            .iter()
            .map(|e| e.name.as_literal().unwrap().as_str())
            .collect();
        assert_eq!(
            names,
            ["SpeedEvent", "TeleportEvent", "FollowTrajectoryEvent"]
        );
    }
}
