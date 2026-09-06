//! Typed local preferences, scoped to the same database as the canonical library.
use mirabile_core::ResourceId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct LocalPreferences {
    pub favorites: BTreeSet<ResourceId>,
    pub recent_charts: Vec<ResourceId>,
    pub last_workspace: Option<ResourceId>,
}

impl LocalPreferences {
    pub fn select_chart(&mut self, id: ResourceId) {
        self.recent_charts.retain(|candidate| *candidate != id);
        self.recent_charts.insert(0, id);
        self.recent_charts.truncate(10);
    }
    pub fn retain_charts(&mut self, mut present: impl FnMut(ResourceId) -> bool) {
        self.favorites.retain(|id| present(*id));
        self.recent_charts.retain(|id| present(*id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_selections_are_distinct_ordered_and_limited() {
        let mut preferences = LocalPreferences::default();
        let ids = (0..12).map(|_| ResourceId::new()).collect::<Vec<_>>();
        for id in &ids {
            preferences.select_chart(*id);
        }
        preferences.select_chart(ids[4]);
        assert_eq!(preferences.recent_charts.len(), 10);
        assert_eq!(preferences.recent_charts[0], ids[4]);
        assert_eq!(
            preferences
                .recent_charts
                .iter()
                .filter(|id| **id == ids[4])
                .count(),
            1
        );
        preferences.favorites.insert(ids[4]);
        preferences.retain_charts(|id| id != ids[4]);
        assert!(preferences.favorites.is_empty());
        assert!(!preferences.recent_charts.contains(&ids[4]));
    }
}
