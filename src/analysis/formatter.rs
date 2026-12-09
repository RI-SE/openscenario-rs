//! The text report of an analysis.

use super::types::*;

/// Write `analysis` as a text report with one section for each part of the analysis.
///
/// A section that has no content (for example, no parameters) is not written.
pub fn format_text(analysis: &ScenarioAnalysis) -> String {
    let mut output = String::new();

    // Document Overview
    output.push_str("═══════════════════════════════════════\n");
    output.push_str("📋 DOCUMENT OVERVIEW\n");
    output.push_str("═══════════════════════════════════════\n\n");
    output.push_str(&format!("Document Type: {}\n", analysis.document_type));
    output.push_str(&format!(
        "Description: {}\n",
        analysis.header_info.description
    ));
    output.push_str(&format!("Author: {}\n", analysis.header_info.author));
    output.push_str(&format!("Date: {}\n", analysis.header_info.date));
    output.push_str(&format!(
        "Version: {}.{}\n\n",
        analysis.header_info.rev_major, analysis.header_info.rev_minor
    ));

    // Entity Analysis
    output.push_str("═══════════════════════════════════════\n");
    output.push_str("🚗 ENTITY ANALYSIS\n");
    output.push_str("═══════════════════════════════════════\n\n");
    output.push_str(&format!(
        "Total Entities: {}\n",
        analysis.entity_summary.total_entities
    ));
    output.push_str(&format!(
        "  - Vehicles: {}\n",
        analysis.entity_summary.vehicles
    ));
    output.push_str(&format!(
        "  - Pedestrians: {}\n",
        analysis.entity_summary.pedestrians
    ));
    output.push_str(&format!(
        "  - Catalog References: {}\n",
        analysis.entity_summary.catalog_references
    ));
    output.push_str(&format!(
        "  - Inline Definitions: {}\n\n",
        analysis.entity_summary.inline_definitions
    ));

    if !analysis.entity_summary.entity_details.is_empty() {
        output.push_str("Entity Details:\n");
        for (i, entity) in analysis.entity_summary.entity_details.iter().enumerate() {
            output.push_str(&format!(
                "  [{}] {} ({})\n",
                i + 1,
                entity.entity_name,
                entity.entity_type
            ));
            output.push_str(&format!("      Name: {}\n", entity.name));
            output.push_str(&format!("      Category: {}\n", entity.category));
            output.push_str(&format!("      Definition: {}\n", entity.definition_type));
            if let Some(catalog_info) = &entity.catalog_info {
                output.push_str(&format!(
                    "      Catalog: {}/{}\n",
                    catalog_info.catalog_name, catalog_info.entry_name
                ));
            }
        }
        output.push('\n');
    }

    // Parameter Analysis
    if analysis.parameter_info.total_parameters > 0 {
        output.push_str("═══════════════════════════════════════\n");
        output.push_str("⚙️  PARAMETER ANALYSIS\n");
        output.push_str("═══════════════════════════════════════\n\n");
        output.push_str(&format!(
            "Total Parameters: {}\n",
            analysis.parameter_info.total_parameters
        ));

        // For regular scenarios (not parameter variations), show as single concrete instance
        if analysis.parameter_variation_analysis.is_none() {
            output.push_str("Estimated Combinations: 1 (concrete scenario)\n");
        }
        output.push('\n');

        for (i, param) in analysis.parameter_info.parameters.iter().enumerate() {
            output.push_str(&format!("  [{}] {}\n", i + 1, param.name));
            output.push_str(&format!("      Value: {}\n", param.value));
            output.push_str(&format!("      Type: {}\n", param.parameter_type));
        }
        output.push('\n');
    }

    // Storyboard Analysis
    if let Some(storyboard) = &analysis.storyboard_summary {
        output.push_str("═══════════════════════════════════════\n");
        output.push_str("📖 STORYBOARD SUMMARY\n");
        output.push_str("═══════════════════════════════════════\n\n");

        output.push_str(&format!(
            "Initialization Actions: {} ({} global, {} private)\n",
            storyboard.init_actions_count,
            storyboard.init_global_actions,
            storyboard.init_private_actions
        ));

        output.push_str(&format!("Stories: {}\n", storyboard.stories_count));
        output.push_str(&format!("Acts: {}\n", storyboard.acts_count));
        output.push_str(&format!(
            "Maneuver Groups: {}\n",
            storyboard.maneuver_groups_count
        ));
        output.push_str(&format!("Maneuvers: {}\n", storyboard.maneuvers_count));
        output.push_str(&format!("Events: {}\n", storyboard.events_count));
        output.push_str(&format!("Actions: {}\n", storyboard.actions_count));
        output.push_str(&format!(
            "Unique Actors: {}\n\n",
            storyboard.unique_actors.len()
        ));

        if !storyboard.unique_actors.is_empty() {
            output.push_str("Actors: ");
            output.push_str(&storyboard.unique_actors.join(", "));
            output.push_str("\n\n");
        }

        // Act details
        if !storyboard.act_details.is_empty() {
            output.push_str("Act Breakdown:\n");
            for (i, act) in storyboard.act_details.iter().enumerate() {
                output.push_str(&format!("  [{}] {}\n", i + 1, act.act_name));
                output.push_str(&format!(
                    "      Maneuver Groups: {}\n",
                    act.maneuver_group_count
                ));
                output.push_str(&format!("      Maneuvers: {}\n", act.maneuver_count));
                output.push_str(&format!("      Events: {}\n", act.event_count));
                output.push_str(&format!("      Actions: {}\n", act.action_count));
                if !act.actors.is_empty() {
                    output.push_str(&format!("      Actors: {}\n", act.actors.join(", ")));
                }
            }
            output.push('\n');
        }
    }

    // Catalog Analysis
    output.push_str("═══════════════════════════════════════\n");
    output.push_str("📚 CATALOG INFORMATION\n");
    output.push_str("═══════════════════════════════════════\n\n");
    output.push_str(&format!(
        "Has Catalog Locations: {}\n",
        analysis.catalog_info.has_catalog_locations
    ));
    if analysis.catalog_info.has_catalog_locations {
        output.push_str(&format!(
            "  - Vehicle Catalog: {}\n",
            analysis.catalog_info.vehicle_catalog
        ));
        output.push_str(&format!(
            "  - Pedestrian Catalog: {}\n",
            analysis.catalog_info.pedestrian_catalog
        ));
        output.push_str(&format!(
            "  - Misc Object Catalog: {}\n",
            analysis.catalog_info.misc_object_catalog
        ));
        output.push_str(&format!(
            "  - Controller Catalog: {}\n",
            analysis.catalog_info.controller_catalog
        ));
    }
    output.push('\n');

    // Expression Resolution Analysis
    if let Some(expr_analysis) = &analysis.expression_analysis {
        output.push_str("═══════════════════════════════════════\n");
        output.push_str("🔣 EXPRESSION RESOLUTION ANALYSIS\n");
        output.push_str("═══════════════════════════════════════\n\n");
        output.push_str(&format!(
            "Expressions Found: {}\n",
            expr_analysis.expressions_found
        ));
        output.push_str(&format!(
            "Expressions Resolved: {}\n",
            expr_analysis.expressions_resolved
        ));
        output.push_str(&format!(
            "Expressions Failed: {}\n\n",
            expr_analysis.expressions_failed
        ));

        if !expr_analysis.resolution_examples.is_empty() {
            output.push_str("Example Resolutions:\n");
            for (i, example) in expr_analysis.resolution_examples.iter().enumerate() {
                output.push_str(&format!(
                    "  [{}] {} → {}\n",
                    i + 1,
                    example.original,
                    example.resolved
                ));
                output.push_str(&format!("      Location: {}\n", example.location));
            }
            output.push('\n');
        }
    }

    // Catalog Resolution Analysis
    if let Some(catalog_res) = &analysis.catalog_resolution {
        if catalog_res.resolution_attempts > 0 {
            output.push_str("═══════════════════════════════════════\n");
            output.push_str("🔍 CATALOG RESOLUTION ANALYSIS\n");
            output.push_str("═══════════════════════════════════════\n\n");
            output.push_str(&format!(
                "Resolution Attempts: {}\n",
                catalog_res.resolution_attempts
            ));
            output.push_str(&format!(
                "Successes: {}\n",
                catalog_res.resolution_successes
            ));
            output.push_str(&format!(
                "Failures: {}\n\n",
                catalog_res.resolution_failures
            ));

            if !catalog_res.resolution_results.is_empty() {
                output.push_str("Resolution Details:\n");
                for (i, result) in catalog_res.resolution_results.iter().enumerate() {
                    let status = if result.success { "✓" } else { "✗" };
                    output.push_str(&format!(
                        "  [{}] {} Entity: {} (Catalog: {}/{})\n",
                        i + 1,
                        status,
                        result.entity_name,
                        result.catalog_name,
                        result.entry_name
                    ));

                    if result.success {
                        if let Some(catalog_path) = &result.catalog_file_path {
                            output.push_str(&format!("      Source: {}\n", catalog_path));
                        }
                        if let Some(resolved) = &result.resolved_entity {
                            output.push_str(&format!(
                                "      Type: {} ({})\n",
                                resolved.entity_type, resolved.name
                            ));
                            if let Some(category) = &resolved.category {
                                output.push_str(&format!("      Category: {}\n", category));
                            }
                            if let Some(mass) = resolved.mass {
                                output.push_str(&format!("      Mass: {:.1} kg\n", mass));
                            }
                            if let Some(bb) = &resolved.bounding_box {
                                output.push_str(&format!(
                                    "      Bounding Box: {:.2}m × {:.2}m × {:.2}m (L×W×H)\n",
                                    bb.length, bb.width, bb.height
                                ));
                            }
                            if let Some(vehicle_info) = &resolved.vehicle_info {
                                output.push_str(&format!(
                                    "      Axles: {}, Max Speed: {}\n",
                                    vehicle_info.axle_count,
                                    vehicle_info
                                        .max_speed
                                        .map_or("N/A".to_string(), |s| format!("{:.2} m/s", s))
                                ));
                            }
                            if let Some(ped_info) = &resolved.pedestrian_info {
                                output.push_str(&format!(
                                    "      Pedestrian Category: {}\n",
                                    ped_info.pedestrian_category
                                ));
                            }
                        }
                    } else if let Some(error) = &result.error_message {
                        output.push_str(&format!("      Error: {}\n", error));
                    }
                }
                output.push('\n');
            }
        }
    }

    // Parameter Variation Analysis
    if let Some(param_var) = &analysis.parameter_variation_analysis {
        format_parameter_variation(&mut output, param_var);
    }

    output
}

/// Format parameter variation analysis section
fn format_parameter_variation(output: &mut String, param_var: &ParameterVariationInfo) {
    output.push_str("═══════════════════════════════════════\n");
    output.push_str("📊 PARAMETER VARIATION ANALYSIS\n");
    output.push_str("═══════════════════════════════════════\n\n");

    output.push_str("Referenced Scenario:\n");
    output.push_str(&format!(
        "  Filepath: {}\n",
        param_var.referenced_scenario.filepath
    ));
    output.push_str(&format!(
        "  Resolved Path: {}\n",
        param_var.referenced_scenario.resolved_path
    ));
    output.push_str(&format!(
        "  Loaded Successfully: {}\n",
        param_var.referenced_scenario.loaded_successfully
    ));

    if param_var.referenced_scenario.loaded_successfully {
        output.push_str(&format!(
            "  Description: {}\n",
            param_var.referenced_scenario.description
        ));
        output.push_str(&format!(
            "  Author: {}\n",
            param_var.referenced_scenario.author
        ));
        output.push_str(&format!(
            "  Entities: {}\n",
            param_var.referenced_scenario.entities_count
        ));
        output.push_str(&format!(
            "  Template Parameters: {}\n",
            param_var.referenced_scenario.template_parameters.len()
        ));
    }

    if let Some(error) = &param_var.referenced_scenario.error_message {
        output.push_str(&format!("  Error: {}\n", error));
    }
    output.push('\n');

    output.push_str(&format!(
        "Total Parameters: {}\n",
        param_var.total_parameters
    ));
    output.push_str(&format!(
        "Estimated Combinations: {}\n\n",
        param_var.estimated_combinations
    ));

    if let Some(det_analysis) = &param_var.deterministic_analysis {
        output.push_str("Deterministic Distributions:\n");
        output.push_str(&format!(
            "  Single Distributions: {}\n",
            det_analysis.single_distributions.len()
        ));
        output.push_str(&format!(
            "  Multi Distributions: {}\n",
            det_analysis.multi_distributions_count
        ));

        if !det_analysis.single_distributions.is_empty() {
            output.push_str("\nDistribution Details:\n");
            for (i, dist) in det_analysis.single_distributions.iter().enumerate() {
                output.push_str(&format!("  [{}] {}\n", i + 1, dist.parameter_name));
                output.push_str(&format!("      Type: {}\n", dist.distribution_type));
                output.push_str(&format!("      Value Count: {}\n", dist.value_count));

                if !dist.sample_values.is_empty() {
                    output.push_str(&format!(
                        "      Sample Values: {}\n",
                        dist.sample_values.join(", ")
                    ));
                }

                if let Some(range) = &dist.range_info {
                    output.push_str(&format!(
                        "      Range: {} to {} (step: {})\n",
                        range.lower_limit, range.upper_limit, range.step_width
                    ));
                }
            }
        }
        output.push('\n');
    }

    if let Some(stoch_analysis) = &param_var.stochastic_analysis {
        output.push_str(&format!(
            "Stochastic Distributions: {}\n\n",
            stoch_analysis.distributions_count
        ));
    }
}
