//! The result types of the analysis.
//!
//! The field names and the JSON shape are the same as in the analyzer of Munin, which reads
//! them. Each type is `#[non_exhaustive]`, so a new field is not a breaking change.

use serde::{Deserialize, Serialize};

/// Complete scenario analysis result structure
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScenarioAnalysis {
    /// Document type (Scenario, Catalog, ParameterVariation, Unknown)
    pub document_type: String,
    /// File header metadata
    pub header_info: HeaderInfo,
    /// Entity summary statistics
    pub entity_summary: EntitySummary,
    /// Storyboard analysis (only for Scenario documents)
    pub storyboard_summary: Option<StoryboardSummary>,
    /// Parameter declarations
    pub parameter_info: ParameterInfo,
    /// Catalog location information
    pub catalog_info: CatalogInfo,
    /// Expression resolution analysis (for Scenario documents with expressions)
    pub expression_analysis: Option<ExpressionAnalysisInfo>,
    /// Catalog resolution analysis (detailed resolution attempts)
    pub catalog_resolution: Option<CatalogResolutionInfo>,
    /// Parameter variation analysis (for ParameterVariation documents)
    pub parameter_variation_analysis: Option<ParameterVariationInfo>,
}

/// File header information from the XOSC file
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HeaderInfo {
    pub description: String,
    pub author: String,
    pub date: String,
    pub rev_major: u16,
    pub rev_minor: u16,
}

/// Entity analysis summary
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntitySummary {
    pub total_entities: usize,
    pub vehicles: usize,
    pub pedestrians: usize,
    pub misc_objects: usize,
    pub catalog_references: usize,
    pub inline_definitions: usize,
    pub entity_details: Vec<EntityDetail>,
}

/// Individual entity details
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntityDetail {
    pub entity_name: String,
    pub entity_type: String,     // "Vehicle", "Pedestrian", "MiscObject"
    pub definition_type: String, // "Inline" or "CatalogReference"
    pub name: String,            // Vehicle/pedestrian name
    pub category: String,        // Vehicle/pedestrian category
    pub catalog_info: Option<CatalogReferenceInfo>,
}

/// Catalog reference information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogReferenceInfo {
    pub catalog_name: String,
    pub entry_name: String,
}

/// Storyboard structure summary
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoryboardSummary {
    pub init_actions_count: usize,
    pub init_global_actions: usize,
    pub init_private_actions: usize,
    pub stories_count: usize,
    pub acts_count: usize,
    pub maneuver_groups_count: usize,
    pub maneuvers_count: usize,
    pub events_count: usize,
    pub actions_count: usize,
    pub unique_actors: Vec<String>,
    pub initialization_details: Vec<InitializationDetail>,
    pub act_details: Vec<ActDetail>,
}

/// Initialization action details
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InitializationDetail {
    pub entity_name: String,
    pub action_type: String,
    pub position_info: Option<String>,
    pub speed_info: Option<String>,
}

/// Act structure details
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActDetail {
    pub act_name: String,
    pub maneuver_group_count: usize,
    pub maneuver_count: usize,
    pub event_count: usize,
    pub action_count: usize,
    pub actors: Vec<String>,
}

/// Parameter declaration information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ParameterInfo {
    pub total_parameters: usize,
    pub parameters: Vec<ParameterDetail>,
}

/// Individual parameter details
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ParameterDetail {
    pub name: String,
    pub value: String,
    pub parameter_type: String,
}

/// Catalog location information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogInfo {
    pub has_catalog_locations: bool,
    pub vehicle_catalog: bool,
    pub pedestrian_catalog: bool,
    pub misc_object_catalog: bool,
    pub controller_catalog: bool,
    pub environment_catalog: bool,
    pub maneuver_catalog: bool,
    pub trajectory_catalog: bool,
    pub route_catalog: bool,
}

/// Expression resolution analysis information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExpressionAnalysisInfo {
    pub expressions_found: usize,
    pub expressions_resolved: usize,
    pub expressions_failed: usize,
    pub resolution_examples: Vec<ExpressionResolutionExample>,
}

/// Example of an expression resolution
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExpressionResolutionExample {
    pub original: String,
    pub resolved: String,
    pub location: String,
}

/// Catalog resolution analysis information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogResolutionInfo {
    pub resolution_attempts: usize,
    pub resolution_successes: usize,
    pub resolution_failures: usize,
    pub resolution_results: Vec<CatalogResolutionDetail>,
}

/// Individual catalog resolution result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogResolutionDetail {
    pub entity_name: String,
    pub catalog_name: String,
    pub entry_name: String,
    pub resolution_type: String, // "entity" or "controller"
    pub success: bool,
    pub error_message: Option<String>,
    pub catalog_file_path: Option<String>,
    pub resolved_entity: Option<ResolvedEntityProperties>,
}

/// Properties of a resolved entity from catalog
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResolvedEntityProperties {
    pub entity_type: String, // "Vehicle", "Pedestrian", "Controller", "MiscObject"
    pub name: String,
    pub category: Option<String>,
    pub mass: Option<f64>,
    pub bounding_box: Option<BoundingBoxInfo>,
    pub vehicle_info: Option<VehicleInfo>,
    pub pedestrian_info: Option<PedestrianInfo>,
}

/// Bounding box information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoundingBoxInfo {
    pub length: f64,
    pub width: f64,
    pub height: f64,
}

/// Vehicle-specific information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VehicleInfo {
    pub vehicle_category: String,
    pub axle_count: usize,
    pub max_speed: Option<f64>,
    pub max_acceleration: Option<f64>,
    pub max_deceleration: Option<f64>,
}

/// Pedestrian-specific information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PedestrianInfo {
    pub pedestrian_category: String,
    pub model_type: Option<String>,
}

/// Parameter variation analysis information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ParameterVariationInfo {
    pub referenced_scenario: ReferencedScenarioInfo,
    pub deterministic_analysis: Option<DeterministicAnalysis>,
    pub stochastic_analysis: Option<StochasticAnalysis>,
    pub total_parameters: usize,
    pub estimated_combinations: usize,
}

/// Referenced scenario information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReferencedScenarioInfo {
    pub filepath: String,
    pub resolved_path: String,
    pub loaded_successfully: bool,
    pub description: String,
    pub author: String,
    pub entities_count: usize,
    pub template_parameters: Vec<String>,
    pub error_message: Option<String>,
}

/// Deterministic distribution analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeterministicAnalysis {
    pub single_distributions: Vec<DistributionDetail>,
    pub multi_distributions_count: usize,
    pub total_combinations: usize,
}

/// Stochastic distribution analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StochasticAnalysis {
    pub distributions_count: usize,
}

/// Individual distribution details
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DistributionDetail {
    pub parameter_name: String,
    pub distribution_type: String,
    pub value_count: usize,
    pub sample_values: Vec<String>,
    pub range_info: Option<RangeInfo>,
}

/// Range distribution information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RangeInfo {
    pub lower_limit: String,
    pub upper_limit: String,
    pub step_width: String,
    pub calculated_count: usize,
}
