//! The combined report of the XSD check and the semantic check, through the embedded schema.

#![cfg(feature = "validation")]

use openscenario_rs::validation::{validate_xml, FindingSource, Severity, XsdValidator};

const VALID: &str = include_str!("data/cut_in_101_exam.xosc");

fn undefined_actor() -> String {
    VALID.replacen(
        r#"<EntityRef entityRef="Ego" />"#,
        r#"<EntityRef entityRef="Nobody"/>"#,
        1,
    )
}

#[test]
fn report_has_the_findings_of_each_check() {
    struct Row {
        name: &'static str,
        xml: String,
        // (source, category) pairs that must be present as errors
        expect_errors: Vec<(FindingSource, &'static str)>,
        has_xsd_line: bool,
        no_errors: bool,
    }
    let rows = [
        Row {
            name: "schema-invalid element",
            xml: VALID.replacen("<Entities>", "<Entities><Bogus/>", 1),
            expect_errors: vec![(FindingSource::Xsd, "ElementNotAllowed")],
            has_xsd_line: true,
            no_errors: false,
        },
        Row {
            name: "schema-valid scenario with undefined actor",
            xml: undefined_actor(),
            expect_errors: vec![(FindingSource::Semantic, "InvalidReference")],
            has_xsd_line: false,
            no_errors: false,
        },
        Row {
            name: "valid scenario",
            xml: VALID.to_string(),
            expect_errors: vec![],
            has_xsd_line: false,
            no_errors: true,
        },
        Row {
            name: "not a scenario",
            xml: "<OpenSCENARIO/>".to_string(),
            expect_errors: vec![
                (FindingSource::Xsd, "ValidationError"),
                (FindingSource::Parse, "ParseError"),
            ],
            has_xsd_line: false,
            no_errors: false,
        },
    ];

    let mut validator = XsdValidator::embedded().expect("embedded schema loads");
    for row in rows {
        let report = validator
            .validate_xml(&row.xml)
            .unwrap_or_else(|e| panic!("{}: tool failure: {e}", row.name));
        let errors: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .collect();
        assert_eq!(
            report.has_errors(),
            !row.no_errors,
            "{}: {errors:?}",
            row.name
        );
        for (source, category) in &row.expect_errors {
            assert!(
                errors
                    .iter()
                    .any(|f| f.source == *source && f.category == *category),
                "{}: no {source:?}/{category} in {errors:?}",
                row.name
            );
        }
        if row.has_xsd_line {
            assert!(
                errors
                    .iter()
                    .any(|f| f.source == FindingSource::Xsd && f.line.is_some()),
                "{}: no XSD finding with a line in {errors:?}",
                row.name
            );
        }
        if row.no_errors {
            assert!(errors.is_empty(), "{}: {errors:?}", row.name);
        }
    }

    // The free function gives the same verdict as the method.
    assert!(validate_xml(&undefined_actor()).unwrap().has_errors());
}
