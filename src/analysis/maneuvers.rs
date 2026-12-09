//! The maneuvers of a maneuver group that come from a catalog.
//!
//! A `ManeuverGroup` holds `CatalogReference` elements and then inline `Maneuver` elements
//! (`Schema/OpenSCENARIO.xsd`, `ManeuverGroup`). The storyboard sections count and describe
//! the maneuvers of both kinds. A reference that does not resolve adds no maneuver. It gives a
//! `CatalogResolutionDetail` with `success: false`.

use super::analyzer::text_or;
use super::catalogs::Resolver;
use super::types::CatalogResolutionDetail;
use crate::types::catalogs::locations::CatalogLocations;
use crate::types::scenario::story::{Maneuver, ManeuverGroup, ScenarioStory};
use std::collections::HashMap;
use std::path::Path;

/// The position of a maneuver group: its story, its act in the story, and itself in the act.
type GroupPosition = (usize, usize, usize);

/// The maneuvers that the catalog references of each maneuver group resolve to.
pub(super) struct ResolvedManeuvers {
    by_group: HashMap<GroupPosition, Vec<Maneuver>>,
    /// One entry for each catalog reference of a maneuver group, in document order.
    pub(super) details: Vec<CatalogResolutionDetail>,
}

impl ResolvedManeuvers {
    /// Resolve the catalog references of the maneuver groups in `stories`.
    pub(super) fn resolve(
        stories: &[ScenarioStory],
        locations: Option<&CatalogLocations>,
        parameters: &HashMap<String, String>,
        base_dir: &Path,
    ) -> Self {
        let none = CatalogLocations::new();
        let resolver = Resolver {
            locations: locations.unwrap_or(&none),
            parameters,
            base_dir,
        };
        let mut resolved = Self {
            by_group: HashMap::new(),
            details: Vec::new(),
        };
        for (story_index, story) in stories.iter().enumerate() {
            for (act_index, act) in story.acts.iter().enumerate() {
                for (group_index, group) in act.maneuver_groups.iter().enumerate() {
                    let group_name = text_or(&group.name, "Unknown");
                    for reference in &group.catalog_reference {
                        let (detail, maneuver) = resolver.resolve_maneuver(&group_name, reference);
                        resolved.details.push(detail);
                        if let Some(maneuver) = maneuver {
                            resolved
                                .by_group
                                .entry((story_index, act_index, group_index))
                                .or_default()
                                .push(maneuver);
                        }
                    }
                }
            }
        }
        resolved
    }

    /// The maneuvers of `group`: the resolved references first, then the inline maneuvers.
    pub(super) fn of<'a>(
        &'a self,
        position: GroupPosition,
        group: &'a ManeuverGroup,
    ) -> impl Iterator<Item = &'a Maneuver> {
        self.by_group
            .get(&position)
            .into_iter()
            .flatten()
            .chain(group.maneuvers.iter())
    }
}
