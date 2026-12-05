use std::fmt;

use chrono::{DateTime, Utc};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::error::Error;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Unread,
    Reading,
    Done,
}

impl fmt::Display for Status {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unread => "unread",
            Self::Reading => "reading",
            Self::Done => "done",
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub url: Option<String>,
    pub status: Status,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Shelf {
    next_id: u64,
    entries: Vec<Entry>,
}

impl Default for Shelf {
    fn default() -> Self {
        Self {
            next_id: 1,
            entries: Vec::new(),
        }
    }
}

impl Shelf {
    pub fn add(
        &mut self,
        title: String,
        tags: Vec<String>,
        url: Option<String>,
    ) -> Result<&Entry, Error> {
        if title.trim().is_empty() {
            return Err(Error::EmptyTitle);
        }

        let id = format!("{:x}", self.next_id);
        self.next_id = self.next_id.checked_add(1).ok_or(Error::IdExhausted)?;
        let now = Utc::now();
        let index = self.entries.len();
        self.entries.push(Entry {
            id,
            title,
            tags,
            url,
            status: Status::Unread,
            created_at: now,
            updated_at: now,
        });

        // 返回清单中条目的借用，调用者可以读取新条目，无需克隆。
        Ok(&self.entries[index])
    }

    pub fn set_status(&mut self, id: &str, status: Status) -> Result<(), Error> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| Error::UnknownId(id.to_owned()))?;

        if entry.status == status {
            return Ok(());
        }
        if !matches!(
            (entry.status, status),
            (Status::Unread, Status::Reading | Status::Done) | (Status::Reading, Status::Done)
        ) {
            return Err(Error::InvalidTransition {
                id: id.to_owned(),
                from: entry.status,
                to: status,
            });
        }
        entry.status = status;
        entry.updated_at = Utc::now();
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<Entry, Error> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or_else(|| Error::UnknownId(id.to_owned()))?;
        Ok(self.entries.remove(index))
    }

    // 过滤条件只在查询时使用，返回的条目引用只依赖清单的生命周期。
    pub fn list(&self, tag: Option<&str>, status: Option<Status>) -> Vec<&Entry> {
        self.entries
            .iter()
            .filter(|entry| {
                tag.is_none_or(|tag| entry.tags.iter().any(|value| value == tag))
                    && status.is_none_or(|status| entry.status == status)
            })
            .collect()
    }

    pub fn search(&self, keyword: &str) -> Vec<&Entry> {
        let keyword = keyword.to_lowercase();
        self.entries
            .iter()
            .filter(|entry| {
                std::iter::once(entry.title.as_str())
                    .chain(entry.tags.iter().map(String::as_str))
                    .chain(entry.url.as_deref())
                    .any(|value| value.to_lowercase().contains(&keyword))
            })
            .collect()
    }

    pub fn has_valid_ids(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        self.next_id > 0
            && self.entries.iter().all(|entry| {
                u64::from_str_radix(&entry.id, 16).is_ok_and(|id| {
                    id > 0 && id < self.next_id && entry.id == format!("{id:x}") && seen.insert(id)
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_transitions_and_missing_ids() -> Result<(), Error> {
        let mut shelf = Shelf::default();
        let entry = shelf.add("Rust".into(), vec![], None)?;
        let id = entry.id.clone();
        assert_eq!(entry.status, Status::Unread);
        shelf.set_status(&id, Status::Reading)?;
        assert_eq!(shelf.list(None, Some(Status::Reading)).len(), 1);
        shelf.set_status(&id, Status::Done)?;
        let updated_at = shelf.list(None, Some(Status::Done))[0].updated_at;
        shelf.set_status(&id, Status::Done)?;
        assert_eq!(
            shelf.list(None, Some(Status::Done))[0].updated_at,
            updated_at
        );
        assert!(matches!(
            shelf.set_status(&id, Status::Reading),
            Err(Error::InvalidTransition { .. })
        ));
        assert!(matches!(
            shelf.set_status("missing", Status::Done),
            Err(Error::UnknownId(_))
        ));
        Ok(())
    }

    #[test]
    fn search_and_combined_filters() -> Result<(), Error> {
        let mut shelf = Shelf::default();
        let id = shelf
            .add(
                "Rust 所有权".into(),
                vec!["书".into(), "Ferris".into()],
                Some("https://example.org/ownership".into()),
            )?
            .id
            .clone();
        shelf.add("借用".into(), vec!["书".into()], None)?;
        shelf.set_status(&id, Status::Done)?;
        for keyword in ["RUST", "所有权", "ferris", "OWNERSHIP"] {
            assert_eq!(shelf.search(keyword)[0].id, id);
            assert_eq!(shelf.search(keyword).len(), 1);
        }
        assert!(shelf.search("不存在").is_empty());
        assert_eq!(shelf.list(Some("书"), None).len(), 2);
        assert_eq!(shelf.list(Some("书"), Some(Status::Done))[0].id, id);
        assert!(shelf.list(Some("Ferris"), Some(Status::Unread)).is_empty());
        Ok(())
    }
}
