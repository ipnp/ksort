use std::cmp::Ordering;

use ksort::{natural_cmp, parse_lines, sort_entries, SortMode};

#[test]
fn parses_key_value_lines() {
    let entries = parse_lines("# note\nb=2\na = 1\n\nbroken\nc=3\n");
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].key, "b");
    assert_eq!(entries[1].value, "1");
    assert_eq!(entries[2].line_no, 6);
}

#[test]
fn numeric_keys_sort_naturally() {
    let mut entries = parse_lines("item10=x\nitem2=y\nitem1=z\n");
    sort_entries(&mut entries, SortMode::Numeric);
    let keys: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
    assert_eq!(keys, ["item1", "item2", "item10"]);
}

#[test]
fn lexical_mode_is_plain() {
    let mut entries = parse_lines("a10=x\na2=y\na1=z\n");
    sort_entries(&mut entries, SortMode::Lexical);
    let keys: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
    assert_eq!(keys, ["a1", "a10", "a2"]);
}

#[test]
fn duplicate_keys_keep_first_seen_order() {
    let mut entries = parse_lines("b=1\na=2\nb=3\n");
    sort_entries(&mut entries, SortMode::Lexical);
    let pairs: Vec<(&str, &str)> = entries
        .iter()
        .map(|entry| (entry.key.as_str(), entry.value.as_str()))
        .collect();
    assert_eq!(pairs, [("a", "2"), ("b", "1"), ("b", "3")]);
}

#[test]
fn natural_compare_handles_numeric_chunks() {
    assert_eq!(natural_cmp("v9", "v10"), Ordering::Less);
    assert_eq!(natural_cmp("v10", "v9"), Ordering::Greater);
    assert_eq!(natural_cmp("v10", "v10"), Ordering::Equal);
}
