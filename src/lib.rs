#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub value: String,
    pub raw: String,
    pub line_no: usize,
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

pub fn render(entries: &[Entry]) -> String {
    entries
        .iter()
        .map(|entry| entry.raw.trim_end_matches('\n'))
        .collect::<Vec<_>>()
        .join("\n")
}
