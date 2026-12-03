// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-core-feature: core feature component model.
//!
//! Real implementation: features, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreFeatureError {
    EmptyFeatureName,
    DuplicateFeature(String),
    EmptyEventSubject,
}

impl fmt::Display for CoreFeatureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFeatureName => write!(f, "feature name must not be empty"),
            Self::DuplicateFeature(id) => write!(f, "duplicate feature {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for CoreFeatureError {}

pub struct CoreFeature {
    pub name: String,
    features: BTreeMap<String, Feature>,
    events: BTreeMap<String, Event>,
}

impl CoreFeature {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            features: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_feature(&mut self, item: Feature) -> Result<(), CoreFeatureError> {
        if item.name.trim().is_empty() {
            return Err(CoreFeatureError::EmptyFeatureName);
        }
        let id = item.id.clone();
        if self.features.contains_key(&id) {
            return Err(CoreFeatureError::DuplicateFeature(id.clone()));
        }
        self.features.insert(id, item);
        Ok(())
    }

    pub fn feature_count(&self) -> usize {
        self.features.len()
    }

    pub fn get_feature(&self, id: &str) -> Option<&Feature> {
        self.features.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), CoreFeatureError> {
        if event.subject.trim().is_empty() {
            return Err(CoreFeatureError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_feature(id: &str, name: &str) -> Feature {
        Feature {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = CoreFeature::new("CoreFeature");
        assert_eq!(m.name, "CoreFeature");
        assert_eq!(m.feature_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_feature() {
        let mut m = CoreFeature::new("CoreFeature");
        m.add_feature(sample_feature("a1", "Alpha")).unwrap();
        assert_eq!(m.feature_count(), 1);
        assert!(m.get_feature("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = CoreFeature::new("CoreFeature");
        assert!(m.add_feature(sample_feature("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = CoreFeature::new("CoreFeature");
        m.add_feature(sample_feature("x", "One")).unwrap();
        assert!(m.add_feature(sample_feature("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = CoreFeature::new("CoreFeature");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
