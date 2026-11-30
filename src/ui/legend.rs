/*
 * Copyright 2026 Federico D'Ambrosio
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! The layout of a graph legend. The terminal and the exports use the same layout.

/// How a renderer measures legend text, in its own units: terminal cells, or
/// the pixels of an export. Each renderer has its own type (ADR-0008).
pub(crate) trait LegendMetrics {
    /// Returns the width of a swatch and the space after it.
    fn swatch(&self) -> f64;
    /// Returns the space between two entries in a row.
    fn gap(&self) -> f64;
    /// Returns the width of the label `label`.
    fn width(&self, label: &str) -> f64;
    /// Returns the label `label`, cut short to fit in `width`.
    fn shorten(&self, label: &str, width: f64) -> String;
}

/// A graph legend laid out in rows.
pub(crate) struct LegendLayout {
    pub(crate) entries: Vec<LegendEntry>,
    /// Where "+N more" starts on the last row, and the text, when some
    /// entries did not fit.
    pub(crate) more: Option<(f64, String)>,
    pub(crate) rows: usize,
}

/// One legend label, with its series index and its place in the legend.
pub(crate) struct LegendEntry {
    pub(crate) index: usize,
    pub(crate) label: String,
    pub(crate) x: f64,
    pub(crate) row: usize,
}

/// Lays legend entries out in rows of `width`, and cuts short any label wider
/// than a row. Past `max_rows`, the last row ends with "+N more" in place of
/// the entries that do not fit.
pub(crate) fn layout_legend<M: LegendMetrics>(
    items: Vec<(usize, String)>,
    width: f64,
    max_rows: usize,
    metrics: &M,
) -> LegendLayout {
    debug_assert!(
        metrics.swatch() >= 0.0 && metrics.gap() >= 0.0,
        "the swatch and the gap are not negative"
    );
    let count = items.len();
    let entries = place_entries(items, width, metrics);
    let rows = entries.last().map_or(0, |entry| entry.row + 1);
    debug_assert!(
        entries.len() == count && rows <= count,
        "each item has an entry, and each row has an entry"
    );
    if rows <= max_rows {
        return LegendLayout {
            entries,
            more: None,
            rows,
        };
    }
    cut_to_rows(entries, width, max_rows, metrics)
}

/// Returns the width of the entry with the label `label`: its swatch and its label.
fn entry_width<M: LegendMetrics>(label: &str, metrics: &M) -> f64 {
    metrics.swatch() + metrics.width(label)
}

/// Gives each item a row and a place in the row. An item that does not fit
/// after the others in a row starts the next row.
fn place_entries<M: LegendMetrics>(
    items: Vec<(usize, String)>,
    width: f64,
    metrics: &M,
) -> Vec<LegendEntry> {
    let mut entries: Vec<LegendEntry> = Vec::with_capacity(items.len());
    let (mut x, mut row) = (0.0, 0);
    for (index, label) in items {
        let label = metrics.shorten(&label, width - metrics.swatch());
        let label_width = entry_width(&label, metrics);
        if x > 0.0 && x + label_width > width {
            x = 0.0;
            row += 1;
        }
        entries.push(LegendEntry {
            index,
            label,
            x,
            row,
        });
        x += label_width + metrics.gap();
    }
    debug_assert!(
        entries
            .iter()
            .zip(entries.iter().skip(1))
            .all(|(a, b)| a.row <= b.row),
        "the rows of the entries do not go down"
    );
    debug_assert!(
        entries
            .first()
            .is_none_or(|entry| entry.x == 0.0 && entry.row == 0),
        "the first entry starts the first row"
    );
    entries
}

/// Keeps the entries of the first `max_rows` rows, and puts "+N more" at the
/// end of the last row. It drops entries from the end until "+N more" fits.
fn cut_to_rows<M: LegendMetrics>(
    mut entries: Vec<LegendEntry>,
    width: f64,
    max_rows: usize,
    metrics: &M,
) -> LegendLayout {
    let total = entries.len();
    let last_row = max_rows.max(1) - 1;
    entries.retain(|entry| entry.row <= last_row);
    debug_assert!(entries.len() < total, "the rows cut some entries");
    let mut more = (0.0, String::new());
    // Each pass drops one entry. "+N more" always fits after the last entry
    // goes, so one pass more than the entries is enough.
    for _ in 0..=entries.len() {
        let label = format!("+{} more", total - entries.len());
        let x = match entries.last() {
            Some(entry) if entry.row == last_row => {
                entry.x + entry_width(&entry.label, metrics) + metrics.gap()
            }
            _ => 0.0,
        };
        let fits = x == 0.0 || x + metrics.width(&label) <= width;
        more = (x, label);
        if fits {
            break;
        }
        entries.pop();
    }
    debug_assert!(!more.1.is_empty(), "the legend has a \"+N more\" text");
    LegendLayout {
        entries,
        more: Some(more),
        rows: last_row + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One unit per character, a swatch of 2 and a gap of 2, as in a terminal.
    struct Cells;

    impl LegendMetrics for Cells {
        fn swatch(&self) -> f64 {
            2.0
        }

        fn gap(&self) -> f64 {
            2.0
        }

        fn width(&self, label: &str) -> f64 {
            label.chars().count() as f64
        }

        fn shorten(&self, label: &str, width: f64) -> String {
            if label.chars().count() as f64 <= width {
                label.to_string()
            } else {
                let keep = (width as usize).saturating_sub(1);
                label.chars().take(keep).chain(['…']).collect()
            }
        }
    }

    fn items(labels: &[&str]) -> Vec<(usize, String)> {
        labels
            .iter()
            .enumerate()
            .map(|(index, label)| (index, label.to_string()))
            .collect()
    }

    #[test]
    fn entries_wrap_into_rows() {
        // Each entry is 2 + 8 wide, and 2 apart: two fit in 22.
        let legend = layout_legend(items(&["client-1"; 3]), 22.0, 3, &Cells);
        assert_eq!(legend.rows, 2);
        let places = legend
            .entries
            .iter()
            .map(|entry| (entry.x, entry.row))
            .collect::<Vec<_>>();
        assert_eq!(places, [(0.0, 0), (12.0, 0), (0.0, 1)]);
        assert!(legend.more.is_none());
    }

    #[test]
    fn labels_wider_than_a_row_are_shortened() {
        let legend = layout_legend(items(&["nexus-uar-docker-token-svc"]), 12.0, 3, &Cells);
        assert_eq!(legend.entries[0].label, "nexus-uar…");
    }

    #[test]
    fn entries_past_the_last_row_become_more() {
        let legend = layout_legend(items(&["client-1"; 10]), 22.0, 2, &Cells);
        assert_eq!(legend.rows, 2);
        assert_eq!(legend.entries.len(), 3);
        // "+7 more" is 7 wide: it fits after the one entry on the last row.
        assert_eq!(legend.more, Some((12.0, "+7 more".to_string())));
    }

    #[test]
    fn more_replaces_entries_until_it_fits() {
        // The last row is full, so its second entry gives way to "+9 more".
        let legend = layout_legend(items(&["client-1"; 10]), 22.0, 1, &Cells);
        assert_eq!(legend.entries.len(), 1);
        assert_eq!(legend.more, Some((12.0, "+9 more".to_string())));
    }
}
