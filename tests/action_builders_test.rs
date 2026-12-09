#[cfg(feature = "builder")]
mod action_builder_tests {
    use openscenario_rs::builder::actions::ActionBuilder;
    use openscenario_rs::builder::actions::{SpeedActionBuilder, TeleportActionBuilder};

    #[test]
    fn test_speed_action_builder() {
        let action = SpeedActionBuilder::new()
            .for_entity("ego")
            .to_speed(30.0)
            .build_action()
            .unwrap();

        // Verify the action was built correctly
        match action {
            openscenario_rs::types::actions::wrappers::PrivateAction::LongitudinalAction(long_action) => {
                match long_action.longitudinal_action_choice {
                    openscenario_rs::types::actions::movement::LongitudinalActionChoice::SpeedAction(speed_action) => {
                        let abs_target = speed_action
                            .speed_action_target
                            .target
                            .as_absolute()
                            .expect("Expected AbsoluteTargetSpeed branch");
                        assert_eq!(abs_target.value.as_literal(), Some(&30.0));
                    }
                    _ => panic!("Expected SpeedAction"),
                }
            }
            _ => panic!("Expected LongitudinalAction"),
        }
    }

    #[test]
    fn test_teleport_action_builder() {
        let action = TeleportActionBuilder::new()
            .for_entity("ego")
            .to()
            .world_position(100.0, 200.0, 0.0)
            .build_action()
            .unwrap();

        match action {
            openscenario_rs::types::actions::wrappers::PrivateAction::TeleportAction(
                teleport_action,
            ) => {
                let world = teleport_action
                    .position
                    .world_position()
                    .expect("expected the WorldPosition branch");
                assert_eq!(world.x.as_literal(), Some(&100.0));
                assert_eq!(world.y.as_literal(), Some(&200.0));
            }
            _ => panic!("Expected TeleportAction"),
        }
    }

    /// `ActivateControllerActionBuilder`'s four domain flags and the two presets reach the
    /// four required attributes of XSD `ActivateControllerAction`. Each flag is off until set.
    #[test]
    fn activate_controller_flags_reach_the_attributes() {
        use openscenario_rs::builder::actions::ActivateControllerActionBuilder as B;

        // (builder, lateral, longitudinal, lighting, animation)
        let cases: Vec<(&str, B, [bool; 4])> = vec![
            ("none set", B::new(), [false; 4]),
            (
                "lateral",
                B::new().lateral(true),
                [true, false, false, false],
            ),
            (
                "longitudinal",
                B::new().longitudinal(true),
                [false, true, false, false],
            ),
            (
                "lighting",
                B::new().lighting(true),
                [false, false, true, false],
            ),
            (
                "animation",
                B::new().animation(true),
                [false, false, false, true],
            ),
            ("all_domains", B::new().all_domains(), [true; 4]),
            (
                "movement_only",
                B::new().movement_only(),
                [true, true, false, false],
            ),
            (
                "movement_only overrides earlier lighting",
                B::new().lighting(true).animation(true).movement_only(),
                [true, true, false, false],
            ),
            (
                "flag switched off again",
                B::new().all_domains().lateral(false),
                [false, true, true, true],
            ),
        ];
        for (label, builder, [lat, long, light, anim]) in cases {
            let action = builder.for_entity("ego").build_action().unwrap();
            let xml = quick_xml::se::to_string(&action).unwrap();
            assert_eq!(
                xml,
                format!(
                    r#"<ControllerAction><ActivateControllerAction longitudinal="{long}" lateral="{lat}" lighting="{light}" animation="{anim}"/></ControllerAction>"#
                ),
                "{label}"
            );
        }
    }

    /// `AssignControllerActionBuilder` writes the controller it is given, by value or with a
    /// literal or `$parameter` `controllerType`, and refuses to build without one.
    #[test]
    fn assign_controller_writes_the_controller_or_reports_its_absence() {
        use openscenario_rs::builder::actions::AssignControllerActionBuilder as B;
        use openscenario_rs::builder::BuilderError;
        use openscenario_rs::types::basic::Value;
        use openscenario_rs::types::controllers::Controller;
        use openscenario_rs::types::enums::ControllerType;

        let given = Controller {
            name: Value::Literal("Given".to_string()),
            controller_type: None,
            parameter_declarations: None,
            properties: None,
        };
        let cases = [
            (
                "controller()",
                B::new().for_entity("ego").controller(given),
                r#"<Controller name="Given"/>"#,
            ),
            (
                "with_controller",
                B::new().with_controller("Lateral", ControllerType::Lateral),
                r#"<Controller name="Lateral" controllerType="lateral"/>"#,
            ),
            (
                "with_controller_type_param",
                B::new().with_controller_type_param("Param", "CtrlType"),
                r#"<Controller name="Param" controllerType="$CtrlType"/>"#,
            ),
            (
                "the last controller set wins",
                B::new()
                    .with_controller("First", ControllerType::Movement)
                    .with_controller_type_param("Second", "CtrlType"),
                r#"<Controller name="Second" controllerType="$CtrlType"/>"#,
            ),
        ];
        for (label, builder, controller_xml) in cases {
            let xml = quick_xml::se::to_string(&builder.build_action().unwrap()).unwrap();
            assert_eq!(
                xml,
                format!(
                    "<ControllerAction><AssignControllerAction>{controller_xml}</AssignControllerAction></ControllerAction>"
                ),
                "{label}"
            );
        }

        let builder = B::new().for_entity("ego");
        for result in [builder.validate(), B::new().build_action().map(|_| ())] {
            match result {
                Err(BuilderError::ValidationError { message, .. }) => {
                    assert_eq!(
                        message,
                        "Controller is required for assign controller action"
                    );
                }
                other => panic!("expected a validation error, got {other:?}"),
            }
        }
    }
}
