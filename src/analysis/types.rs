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
    /// Global actions plus `<Private>` elements of `Init/Actions`. It does not count
    /// `PrivateAction` elements: use `init_private_action_count` for those.
    pub init_actions_count: usize,
    /// Number of `GlobalAction` elements of `Init/Actions`.
    pub init_global_actions: usize,
    /// Number of `<Private>` elements of `Init/Actions`: one for each entity that has init
    /// actions. It does not count `PrivateAction` elements: use `init_private_action_count`
    /// for those.
    pub init_private_actions: usize,
    /// Number of `PrivateAction` elements in all `<Private>` elements of `Init`.
    pub init_private_action_count: usize,
    pub stories_count: usize,
    pub acts_count: usize,
    pub maneuver_groups_count: usize,
    pub maneuvers_count: usize,
    pub events_count: usize,
    pub actions_count: usize,
    pub unique_actors: Vec<String>,
    pub initialization_details: Vec<InitializationDetail>,
    pub act_details: Vec<ActDetail>,
    /// The init actions for each entity, and the environment that the init sets
    pub detailed_init: DetailedInitAnalysis,
    /// The acts of all stories, with their groups, maneuvers, events, actions and triggers
    pub detailed_acts: Vec<DetailedActAnalysis>,
    /// The storyboard tree, depth first: story (level 0), act, maneuver group, maneuver,
    /// event (level 4)
    pub execution_flow: Vec<FlowStep>,
    /// One step for each act, in document order
    pub timeline: Vec<TimelineStep>,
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
    /// The entity of the reference. For a maneuver reference, the maneuver group.
    pub entity_name: String,
    pub catalog_name: String,
    pub entry_name: String,
    pub resolution_type: String, // "entity", "controller" or "maneuver"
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

/// The init section: the initialization of each entity and the environment
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DetailedInitAnalysis {
    /// One entry for each `Private` element of the init, in document order
    pub entity_initializations: Vec<EntityInitialization>,
    /// The last inline `Environment` that a global `EnvironmentAction` of the init sets
    pub environment_setup: Option<EnvironmentSetup>,
}

/// The init actions of one entity
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntityInitialization {
    pub entity_name: String,
    /// The position of the last `TeleportAction`
    pub position_info: Option<PositionInfo>,
    /// The target of the last `SpeedAction`
    pub speed_info: Option<SpeedInfo>,
    /// Every private action of the entity, in document order
    pub actions: Vec<InitActionDetail>,
}

/// The position of a `TeleportAction`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PositionInfo {
    /// The XSD element name of the position (`WorldPosition`, `LanePosition`, ...)
    pub position_type: String,
    /// The coordinates, for a `WorldPosition` or a `LanePosition` only
    pub coordinates: Option<String>,
    /// The heading, if the position has one
    pub heading: Option<String>,
}

/// The target of a `SpeedAction`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeedInfo {
    /// The literal value, `$parameter` or `${expression}`. A relative target adds the
    /// reference entity.
    pub speed_value: String,
    /// "Absolute" or "Relative"
    pub speed_type: String,
}

/// The environment that the init sets
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EnvironmentSetup {
    pub time_of_day: Option<String>,
    pub weather_description: Option<String>,
    pub road_conditions: Option<String>,
}

/// One private action of the init
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InitActionDetail {
    /// The XSD element name of the action (`TeleportAction`, `LongitudinalAction`, ...)
    pub action_type: String,
    /// "Movement", "Coordination", "Control", "Appearance" or "Vehicle"
    pub action_category: String,
}

/// One act, with its triggers and its contents
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DetailedActAnalysis {
    pub act_name: String,
    pub story_name: String,
    /// The position of the act in its story, from 1
    pub execution_order: u32,
    pub start_conditions: Vec<ConditionAnalysis>,
    pub stop_conditions: Vec<ConditionAnalysis>,
    pub maneuver_groups: Vec<DetailedManeuverGroupAnalysis>,
}

/// One maneuver group of an act
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DetailedManeuverGroupAnalysis {
    pub group_name: String,
    pub actors: Vec<String>,
    /// `None` if the value is a parameter reference or an expression
    pub maximum_execution_count: Option<u32>,
    pub maneuvers: Vec<DetailedManeuverAnalysis>,
}

/// One maneuver of a maneuver group
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DetailedManeuverAnalysis {
    pub maneuver_name: String,
    pub events: Vec<DetailedEventAnalysis>,
}

/// One event of a maneuver
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DetailedEventAnalysis {
    pub event_name: String,
    /// The XSD value (`override`, `parallel`, `skip`), or the `$parameter` text
    pub priority: String,
    pub start_conditions: Vec<ConditionAnalysis>,
    pub actions: Vec<EventActionAnalysis>,
}

/// One action of an event
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventActionAnalysis {
    pub action_name: String,
    /// The XSD element name of the action (`LateralAction`, `EnvironmentAction`,
    /// `UserDefinedAction`, ...)
    pub action_type: String,
    /// "Movement", "Coordination", "Control", "Appearance", "Vehicle", "Global" or "Custom"
    pub action_category: String,
}

/// One condition of a trigger
///
/// A trigger is true when one of its condition groups is true. A condition group is true
/// when all of its conditions are true.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConditionAnalysis {
    /// The index of the condition group in the trigger, from 0
    pub condition_group: usize,
    pub condition_name: String,
    /// The XSD element name of the condition (`SimulationTimeCondition`, `SpeedCondition`, ...)
    pub condition_type: String,
    /// The rule and the value of a value condition, for example "greaterThan 2".
    /// `None` for an entity condition.
    pub trigger_value: Option<String>,
}

/// One element of the storyboard tree
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowStep {
    pub step_name: String,
    /// 0 story, 1 act, 2 maneuver group, 3 maneuver, 4 event
    pub level: u32,
    pub description: String,
}

/// One act in the timeline
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TimelineStep {
    /// The position of the act over all stories, from 1
    pub step_order: u32,
    pub step_name: String,
    /// "Act"
    pub step_type: String,
    /// The actors of all maneuver groups of the act, each one time, in document order
    pub actors_involved: Vec<String>,
}
