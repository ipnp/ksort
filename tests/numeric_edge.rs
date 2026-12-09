use std::cmp::Ordering;

use ksort::{natural_cmp, parse_lines, sort_entries, SortMode};

#[test]
fn leading_zeroes_do_not_break_numeric_order() {
    let mut entries = parse_lines("k03=c\nk3=b\nk002=a\n");
    sort_entries(&mut entries, SortMode::Numeric);
    let keys: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
    assert_eq!(keys, ["k002", "k3", "k03"]);
}

#[test]
fn numeric_chunks_compare_by_value() {
    assert_eq!(natural_cmp("run007", "run7"), Ordering::Greater);
    assert_eq!(natural_cmp("run7", "run007"), Ordering::Less);
}
