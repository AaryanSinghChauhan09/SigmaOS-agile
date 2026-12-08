#![forbid(unsafe_code)]
//! SigmaOS-agile: Agile methodology model.
//!
//! Real implementation: sprints, stories, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprint {
    pub id: String,
    pub name: String,
    pub duration: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    pub id: String,
    pub sprint_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgileError {
    EmptySprintName,
    DuplicateSprint(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AgileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySprintName => write!(f, "sprint name must not be empty"),
            Self::DuplicateSprint(id) => write!(f, "duplicate sprint {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AgileError {}

pub struct Agile {
    pub name: String,
    sprints: BTreeMap<String, Sprint>,
    stories: BTreeMap<String, Story>,
}

impl Agile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            sprints: BTreeMap::new(),
            stories: BTreeMap::new(),
        }
    }

    pub fn add_sprint(&mut self, s: Sprint) -> Result<(), AgileError> {
        if s.name.trim().is_empty() {
            return Err(AgileError::EmptySprintName);
        }
        let id = s.id.clone();
        if self.sprints.contains_key(&id) {
            return Err(AgileError::DuplicateSprint(id.clone()));
        }
        self.sprints.insert(id, s);
        Ok(())
    }

    pub fn sprint_count(&self) -> usize {
        self.sprints.len()
    }

    pub fn get_sprint(&self, id: &str) -> Option<&Sprint> {
        self.sprints.get(id)
    }

    pub fn add_story(&mut self, s: Story) {
        self.stories.insert(s.id.clone(), s);
    }

    pub fn get_story(&self, id: &str) -> Option<&Story> {
        self.stories.get(id)
    }
    /// Iterate all sprint entries in id-sorted order.
    pub fn sprint_items(&self) -> impl Iterator<Item = &Sprint> {
        self.sprints.values()
    }
    /// Iterate all story entries in id-sorted order.
    pub fn story_items(&self) -> impl Iterator<Item = &Story> {
        self.stories.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.sprints.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.duration)].join("\t")
            ));
        }
        for e in self.stories.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.sprint_id), flat(&e.title)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AgileError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AgileError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AgileError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_sprint(Sprint {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        duration: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_story(Story {
                        id: v[0].to_string(),
                        sprint_id: v[1].to_string(),
                        title: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Agile::new("Agile");
        assert_eq!(a.name, "Agile");
        assert_eq!(a.sprint_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Agile::new("Agile");
        let sprint = Sprint {
            id: "s1".into(),
            name: "Sprint 1".into(),
            duration: "2 weeks".into(),
        };
        a.add_sprint(sprint).unwrap();
        assert_eq!(a.sprint_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Agile::new("Agile");
        let sprint = Sprint {
            id: "x".into(),
            name: "".into(),
            duration: "x".into(),
        };
        assert!(a.add_sprint(sprint).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Agile::new("Agile");
        let sprint = Sprint {
            id: "x".into(),
            name: "X".into(),
            duration: "x".into(),
        };
        a.add_sprint(sprint).unwrap();
        let sprint2 = Sprint {
            id: "x".into(),
            name: "X".into(),
            duration: "x".into(),
        };
        assert!(a.add_sprint(sprint2).is_err());
    }
}
