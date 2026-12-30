//! Local Codex session usage aggregation.
//!
//! Codex writes JSONL rollout files under `~/.codex/sessions`. Each
//! `event_msg/token_count` line carries a cumulative token counter; this module
//! converts those cumulative snapshots into per-request deltas and groups them
//! by date, provider id, and model. No data leaves the machine.

use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use crate::util::now_unix;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UsageTotals {
    pub requests: u64,
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
}

impl UsageTotals {
    pub fn add(&mut self, other: &UsageTotals) {
        self.requests = self.requests.saturating_add(other.requests);
        self.input_tokens = self.input_tokens.saturating_add(other.input_tokens);
        self.cached_input_tokens = self
            .cached_input_tokens
            .saturating_add(other.cached_input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(other.output_tokens);
    }

    pub fn total_tokens(&self) -> u64 {
        self.input_tokens.saturating_add(self.output_tokens)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UsageRow {
    pub date: String,
    pub provider_id: String,
    pub model: String,
    pub totals: UsageTotals,
}

#[derive(Clone, Debug, Default)]
pub struct UsageSnapshot {
    pub rows: Vec<UsageRow>,
    pub files_scanned: usize,
    pub unreadable_files: usize,
    pub generated_at: u64,
    pub root: PathBuf,
}

impl UsageSnapshot {
    pub fn selected(&self, days: Option<u32>) -> Vec<&UsageRow> {
        match days {
            None => self.rows.iter().collect(),
            Some(days) => {
                let cutoff = cutoff_date(days);
                self.rows
                    .iter()
                    .filter(|row| row.date.as_str() >= cutoff.as_str())
                    .collect()
            }
        }
    }

    pub fn totals(&self, days: Option<u32>) -> UsageTotals {
        let mut totals = UsageTotals::default();
        for row in self.selected(days) {
            totals.add(&row.totals);
        }
        totals
    }

    pub fn daily(&self, days: Option<u32>) -> Vec<(String, UsageTotals)> {
        let mut by_date: HashMap<String, UsageTotals> = HashMap::new();
        for row in self.selected(days) {
            let entry = by_date.entry(row.date.clone()).or_default();
            entry.add(&row.totals);
        }
        let mut list: Vec<_> = by_date.into_iter().collect();
        list.sort_by(|a, b| a.0.cmp(&b.0));
        list
    }

    pub fn has_data(&self) -> bool {
        !self.rows.is_empty()
    }
}

fn token(value: Option<&Value>) -> u64 {
    value.and_then(Value::as_u64).unwrap_or(0)
}

fn timestamp_date(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let date = text.get(..10)?;
    (date.len() == 10
        && date.as_bytes()[4] == b'-'
        && date.as_bytes()[7] == b'-'
        && date.chars().enumerate().all(|(index, ch)| {
            if index == 4 || index == 7 {
                ch == '-'
            } else {
                ch.is_ascii_digit()
            }
        }))
    .then(|| date.to_owned())
}

fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            collect_files(&path, files);
        } else if kind.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("jsonl"))
        {
            files.push(path);
        }
    }
}

fn parse_rollout(path: &Path, rows: &mut HashMap<(String, String, String), UsageTotals>) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut model = "unknown".to_owned();
    let mut provider = "unknown".to_owned();
    let mut fallback_date = String::new();
    let mut previous: Option<(u64, u64, u64)> = None;
    loop {
        line.clear();
        let Ok(read) = reader.read_line(&mut line) else {
            return true;
        };
        if read == 0 {
            break;
        }
        if line.len() > 4 * 1024 * 1024 {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let timestamp = timestamp_date(value.get("timestamp"));
        let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
        let payload = value.get("payload").unwrap_or(&Value::Null);
        match kind {
            "session_meta" => {
                if let Some(id) = payload.get("model_provider").and_then(Value::as_str) {
                    if !id.trim().is_empty() {
                        provider = id.trim().to_owned();
                    }
                }
                if let Some(name) = payload.get("model").and_then(Value::as_str) {
                    if !name.trim().is_empty() {
                        model = name.trim().to_owned();
                    }
                }
                if let Some(date) = timestamp {
                    fallback_date = date;
                }
            }
            "turn_context" => {
                if let Some(name) = payload.get("model").and_then(Value::as_str) {
                    if !name.trim().is_empty() {
                        model = name.trim().to_owned();
                    }
                }
                if let Some(id) = payload.get("model_provider").and_then(Value::as_str) {
                    if !id.trim().is_empty() {
                        provider = id.trim().to_owned();
                    }
                }
            }
            "event_msg" => {
                if payload.get("type").and_then(Value::as_str) != Some("token_count") {
                    continue;
                }
                let Some(info) = payload.get("info") else {
                    continue;
                };
                let Some(total) = info.get("total_token_usage") else {
                    // `last_token_usage` alone is ambiguous when events repeat;
                    // real rollouts include cumulative totals, so ignore it.
                    continue;
                };
                if !total.is_object() {
                    continue;
                }
                let current = (
                    token(total.get("input_tokens")),
                    token(total.get("cached_input_tokens")),
                    token(total.get("output_tokens")),
                );
                let delta = match previous {
                    None => current,
                    Some(previous) => (
                        current.0.saturating_sub(previous.0),
                        current.1.saturating_sub(previous.1),
                        current.2.saturating_sub(previous.2),
                    ),
                };
                previous = Some(current);
                if delta == (0, 0, 0) {
                    continue;
                }
                let date = timestamp.unwrap_or_else(|| fallback_date.clone());
                if date.is_empty() {
                    continue;
                }
                let entry = rows
                    .entry((date, provider.clone(), model.clone()))
                    .or_default();
                entry.requests = entry.requests.saturating_add(1);
                entry.input_tokens = entry.input_tokens.saturating_add(delta.0);
                entry.cached_input_tokens = entry.cached_input_tokens.saturating_add(delta.1);
                entry.output_tokens = entry.output_tokens.saturating_add(delta.2);
            }
            _ => {}
        }
    }
    true
}

pub fn collect_usage(sessions_root: &Path) -> UsageSnapshot {
    let mut files = Vec::new();
    collect_files(sessions_root, &mut files);
    files.sort();
    let mut aggregated: HashMap<(String, String, String), UsageTotals> = HashMap::new();
    let mut unreadable = 0_usize;
    for path in &files {
        if !parse_rollout(path, &mut aggregated) {
            unreadable += 1;
        }
    }
    let mut rows: Vec<UsageRow> = aggregated
        .into_iter()
        .map(|((date, provider_id, model), totals)| UsageRow {
            date,
            provider_id,
            model,
            totals,
        })
        .collect();
    rows.sort_by(|a, b| {
        b.date
            .cmp(&a.date)
            .then_with(|| b.totals.total_tokens().cmp(&a.totals.total_tokens()))
            .then_with(|| a.provider_id.cmp(&b.provider_id))
            .then_with(|| a.model.cmp(&b.model))
    });
    UsageSnapshot {
        rows,
        files_scanned: files.len(),
        unreadable_files: unreadable,
        generated_at: now_unix(),
        root: sessions_root.to_path_buf(),
    }
}

pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    (year, month as u32, day as u32)
}

pub fn date_from_unix(unix_seconds: u64) -> String {
    let (year, month, day) = civil_from_days((unix_seconds / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn cutoff_date(days: u32) -> String {
    let days = days.max(1) as u64 - 1;
    date_from_unix(now_unix().saturating_sub(days * 86_400))
}

pub fn sessions_root_from_home(codex_home: &Path) -> PathBuf {
    codex_home.join("sessions")
}

pub fn default_sessions_root() -> PathBuf {
    sessions_root_from_home(&crate::util::codex_home())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cumulative_usage_into_deltas_and_groups_by_model() {
        let root = std::env::temp_dir().join(format!(
            "chatgpt-zh-usage-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let sessions = root.join("sessions/2026/12/29");
        std::fs::create_dir_all(&sessions).unwrap();
        let events = [
            r#"{"timestamp":"2026-12-29T10:00:00Z","type":"session_meta","payload":{"id":"s1","model_provider":"cz_demo","model":"demo-a"}}"#,
            r#"{"timestamp":"2026-12-29T10:00:01Z","type":"turn_context","payload":{"model":"demo-a"}}"#,
            r#"{"timestamp":"2026-12-29T10:00:02Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":100,"cached_input_tokens":20,"output_tokens":10}}}}"#,
            r#"{"timestamp":"2026-12-29T10:00:03Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":100,"cached_input_tokens":20,"output_tokens":10}}}}"#,
            r#"{"timestamp":"2026-12-29T10:00:04Z","type":"turn_context","payload":{"model":"demo-b"}}"#,
            r#"{"timestamp":"2026-12-29T10:00:05Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":250,"cached_input_tokens":50,"output_tokens":40}}}}"#,
            r#"{"timestamp":"2026-12-29T11:00:00Z","type":"turn_context","payload":{"model":"demo-a"}}"#,
            r#"{"timestamp":"2026-12-29T11:00:02Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":300,"cached_input_tokens":60,"output_tokens":60}}}}"#,
        ];
        std::fs::write(sessions.join("rollout-test.jsonl"), events.join("\n")).unwrap();
        let snapshot = collect_usage(&root.join("sessions"));
        assert_eq!(snapshot.files_scanned, 1);
        assert_eq!(snapshot.rows.len(), 2);
        let a = snapshot
            .rows
            .iter()
            .find(|row| row.model == "demo-a")
            .unwrap();
        assert_eq!(
            a.totals,
            UsageTotals {
                requests: 2,
                input_tokens: 150,
                cached_input_tokens: 30,
                output_tokens: 30
            }
        );
        let b = snapshot
            .rows
            .iter()
            .find(|row| row.model == "demo-b")
            .unwrap();
        assert_eq!(
            b.totals,
            UsageTotals {
                requests: 1,
                input_tokens: 150,
                cached_input_tokens: 30,
                output_tokens: 30
            }
        );
        let totals = snapshot.totals(None);
        assert_eq!(totals.requests, 3);
        assert_eq!(totals.input_tokens, 300);
        assert_eq!(totals.output_tokens, 60);
        assert_eq!(date_from_unix(0), "1970-01-01");
        assert_eq!(date_from_unix(1_798_502_400), "2026-12-29");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn missing_sessions_directory_is_an_empty_snapshot() {
        let root = std::env::temp_dir().join("chatgpt-zh-usage-does-not-exist");
        let snapshot = collect_usage(&root);
        assert!(!snapshot.has_data());
        assert_eq!(snapshot.files_scanned, 0);
        assert_eq!(snapshot.unreadable_files, 0);
    }
}
