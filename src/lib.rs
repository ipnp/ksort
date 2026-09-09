use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub value: String,
    pub raw: String,
    pub line_no: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Lexical,
    Numeric,
}

impl Entry {
    pub fn parse(line: &str, line_no: usize) -> Option<Self> {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return None;
        }
        let (key, value) = trimmed.split_once('=')?;
        let key = key.trim();
        if key.is_empty() {
            return None;
        }
        Some(Self {
            key: key.to_string(),
            value: value.trim().to_string(),
            raw: line.to_string(),
            line_no,
        })
    }
}

pub fn parse_lines(input: &str) -> Vec<Entry> {
    input
        .lines()
        .enumerate()
        .filter_map(|(idx, line)| Entry::parse(line, idx + 1))
        .collect()
}

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut ai = 0;
    let mut bi = 0;
    while ai < ab.len() && bi < bb.len() {
        let ac = ab[ai];
        let bc = bb[bi];
        if ac.is_ascii_digit() && bc.is_ascii_digit() {
            let a_start = ai;
            let b_start = bi;
            while ai < ab.len() && ab[ai].is_ascii_digit() {
                ai += 1;
            }
            while bi < bb.len() && bb[bi].is_ascii_digit() {
                bi += 1;
            }
            let a_digits = &a[a_start..ai];
            let b_digits = &b[b_start..bi];
            let a_trim = a_digits.trim_start_matches('0');
            let b_trim = b_digits.trim_start_matches('0');
            let ord = a_trim
                .len()
                .cmp(&b_trim.len())
                .then_with(|| a_trim.cmp(b_trim));
            if ord != Ordering::Equal {
                return ord;
            }
        } else {
            if ac != bc {
                return ac.cmp(&bc);
            }
            ai += 1;
            bi += 1;
        }
    }
    ab.len().cmp(&bb.len())
}

pub fn sort_entries(entries: &mut [Entry], mode: SortMode) {
    let mut first_seen: HashMap<String, usize> = HashMap::new();
    for entry in entries.iter() {
        first_seen
            .entry(entry.key.clone())
            .or_insert(entry.line_no);
    }
    entries.sort_by(|a, b| {
        let key_order = match mode {
            SortMode::Lexical => a.key.cmp(&b.key),
            SortMode::Numeric => natural_cmp(&a.key, &b.key),
        };
        key_order
            .then_with(|| {
                let a_pos = first_seen.get(&a.key).copied().unwrap_or(a.line_no);
                let b_pos = first_seen.get(&b.key).copied().unwrap_or(b.line_no);
                a_pos.cmp(&b_pos)
            })
            .then_with(|| a.line_no.cmp(&b.line_no))
    });
}

pub fn render(entries: &[Entry]) -> String {
    entries
        .iter()
        .map(|entry| entry.raw.trim_end_matches('\n'))
        .collect::<Vec<_>>()
        .join("\n")
}
