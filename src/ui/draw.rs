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

use super::layout::{DashboardRect, DashboardRectKind, centered_rect, visible_dashboard_rects};
use super::panels::render_panel;
use crate::annotations::AnnotationEvent;
use crate::app::{AppMode, AppState, BackendIndicator, BackendStatus, PanelState};
use crate::{
    dashboard::{DashboardItemId, DashboardRow},
    theme::Theme,
};
use humantime::format_duration;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
};

pub(crate) fn draw_ui(frame: &mut Frame, app: &mut AppState) {
    debug_assert!(app.one_dialog_or_less(), "one dialog is open at most");
    debug_assert!(
        app.selection_in_panels(),
        "the selected panel is in the panel list"
    );
    debug_assert!(
        app.search_is_consistent(),
        "the search text is inside its limit"
    );
    let size = frame.area();
    let theme = app.theme.clone();
    frame.render_widget(
        Block::default().style(Style::default().fg(theme.text).bg(app.background())),
        size,
    );

    // Layout: title bar, charts area, footer
    let [title_area, charts_area, footer_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .areas(size);

    render_title_bar(frame, title_area, app, &theme);
    let selected_rendered_cluster = render_charts_area(frame, charts_area, size, app, &theme);
    app.rendered_annotation_cluster = selected_rendered_cluster;
    render_footer(frame, footer_area, app, &theme);

    if app.mode == AppMode::Search {
        render_search_popup(frame, size, app, &theme);
    }

    super::render_annotation_modal(frame, app);
    super::render_theme_picker(frame, app);
}

/// Draws the title bar with the range, the step and the backend state.
fn render_title_bar(frame: &mut Frame, area: Rect, app: &AppState, theme: &Theme) {
    debug_assert!(area.height <= 3, "the title bar is three rows high or less");
    let mut title_spans = vec![Span::raw(format!(
        "{} — range={} step={}  panels={}  ",
        app.title,
        format_duration(app.range),
        format_duration(app.default_intervals().step),
        normal_panel_count(app),
    ))];
    if !app.is_live() {
        title_spans.push(Span::styled(
            "⏸ PAUSED ",
            Style::default().fg(theme.warning),
        ));
    }
    if let Some(span) = backend_indicator_span(app, theme) {
        title_spans.push(span);
    }
    title_spans.push(Span::raw(
        "(r to refresh, +/- range, [] pan, 0 live, q quit)",
    ));
    debug_assert!(
        (2..=4).contains(&title_spans.len()),
        "the title has the range, the key hints and two state marks at most"
    );
    let title_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border))
        .title_style(Style::default().fg(theme.text))
        .title(Line::from(title_spans).alignment(Alignment::Center));
    frame.render_widget(title_block, area);
}

/// Returns the title bar span for the backend indicator, if there is one.
fn backend_indicator_span(app: &AppState, theme: &Theme) -> Option<Span<'static>> {
    let span = match app.backend_indicator()? {
        BackendIndicator::Connecting => {
            Span::styled("◌ connecting ", Style::default().fg(theme.warning))
        }
        BackendIndicator::Refreshing => {
            Span::styled("⟳ refreshing ", Style::default().fg(theme.warning))
        }
        BackendIndicator::Unreachable => {
            let text = match app.unreachable_cause() {
                Some(cause) => format!("✗ Prometheus unreachable ({cause}) "),
                None => "✗ Prometheus unreachable ".to_string(),
            };
            Span::styled(text, Style::default().fg(theme.error))
        }
    };
    debug_assert!(
        span.content.ends_with(' '),
        "the indicator ends with a space before the key hints"
    );
    debug_assert!(span.style.fg.is_some(), "the indicator has a color");
    Some(span)
}

/// Returns true when the app shows one panel in fullscreen.
fn is_fullscreen(app: &AppState) -> bool {
    app.mode == AppMode::Fullscreen || app.mode == AppMode::FullscreenInspect
}

/// Draws the charts area and returns the annotation cluster of the selected panel.
fn render_charts_area(
    frame: &mut Frame,
    area: Rect,
    size: Rect,
    app: &AppState,
    theme: &Theme,
) -> Option<Vec<AnnotationEvent>> {
    debug_assert!(
        super::layout::rect_inside(size, area),
        "the charts area is inside the frame"
    );
    // Charts area: use Grafana grid if any panel has it, else fallback to 2-column flow
    let charts_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border));
    frame.render_widget(charts_block, area);
    let inner_area = area.inner(Margin {
        vertical: 1,
        horizontal: 1,
    });
    debug_assert!(
        super::layout::rect_inside(area, inner_area),
        "the charts body is inside the charts border"
    );

    if is_fullscreen(app) {
        return render_fullscreen_panel(frame, inner_area, app);
    }
    let mut selected_rendered_cluster = None;
    for item in visible_dashboard_rects(size, app) {
        if let Some(cluster) = render_dashboard_item(frame, &item, app) {
            selected_rendered_cluster = cluster;
        }
    }
    selected_rendered_cluster
}

/// Draws the selected panel over the whole charts area.
fn render_fullscreen_panel(
    frame: &mut Frame,
    inner_area: Rect,
    app: &AppState,
) -> Option<Vec<AnnotationEvent>> {
    debug_assert!(is_fullscreen(app), "the app shows one panel in fullscreen");
    debug_assert!(
        app.cursor_x.is_none_or(f64::is_finite),
        "the cursor is at a finite time"
    );
    let (panel_index, p) = app
        .selected_panel_index()
        .and_then(|index| app.panels.get(index).map(|panel| (index, panel)))?;
    render_panel(frame, inner_area, panel_index, p, app, true, app.cursor_x)
}

/// Draws one item. For the selected panel, it returns `Some` with its annotation cluster.
fn render_dashboard_item(
    frame: &mut Frame,
    item: &DashboardRect,
    app: &AppState,
) -> Option<Option<Vec<AnnotationEvent>>> {
    debug_assert!(!is_fullscreen(app), "the dashboard view draws each item");
    debug_assert!(
        item.disclosure_rect.is_none() || matches!(item.kind, DashboardRectKind::Row { .. }),
        "only a row has a disclosure target"
    );
    let is_selected = app.selected_item == Some(item.id);
    match item.kind {
        DashboardRectKind::Panel { index } => {
            let panel = app.panels.get(index)?;
            let rendered_cluster = render_panel(
                frame,
                item.rect,
                index,
                panel,
                app,
                is_selected,
                app.cursor_x,
            );
            is_selected.then_some(rendered_cluster)
        }
        DashboardRectKind::Row { row_id, depth, .. } => {
            if let Some(row) = app.layout.row(row_id) {
                render_row_header(frame, item.rect, row, depth, is_selected, &app.theme);
            }
            None
        }
        DashboardRectKind::Tabs { group_id, depth } => {
            if let Some(group) = app.layout.tabs(group_id) {
                let titles = group
                    .tabs
                    .iter()
                    .map(|tab| tab.title.clone())
                    .collect::<Vec<_>>();
                let geometry = super::tab_bar_geometry(item.rect, &titles, group.active, depth);
                super::render_tab_bar(frame, &geometry, &app.theme, is_selected);
            }
            None
        }
        DashboardRectKind::TabEmpty { group_id } => {
            frame.render_widget(
                Line::styled(
                    format!("  {}", app.empty_tab_message(group_id)),
                    Style::default().fg(app.theme.text),
                ),
                item.rect,
            );
            None
        }
    }
}

/// Draws the footer: the status details first, then the summary line.
fn render_footer(frame: &mut Frame, area: Rect, app: &AppState, theme: &Theme) {
    let summary = footer_summary(app, theme);
    let detail = build_footer_detail(app);

    // Statuses such as export results come first. The summary alone usually
    // fills the two footer lines, so it hides the statuses that follow it.
    let mut lines = Vec::new();
    if !detail.is_empty() {
        lines.extend(detail.lines().map(|line| Line::raw(line.to_string())));
    }
    lines.push(Line::from(summary));
    debug_assert!(
        lines.len() == detail.lines().count() + 1,
        "the footer has the detail lines and the summary line"
    );
    debug_assert!(area.height <= 2, "the footer is two rows high or less");
    let footer = Paragraph::new(lines).wrap(Wrap { trim: true });
    frame.render_widget(footer, area);
}

/// Returns the footer label of an app mode.
fn mode_label(mode: AppMode) -> &'static str {
    let label = match mode {
        AppMode::Normal => "NORMAL",
        AppMode::Search => "SEARCH",
        AppMode::Fullscreen => "FULLSCREEN",
        AppMode::Inspect => "INSPECT",
        AppMode::FullscreenInspect => "FULLSCREEN INSPECT",
    };
    debug_assert!(!label.is_empty(), "a mode label has text");
    debug_assert!(
        label.chars().all(|c| c.is_ascii_uppercase() || c == ' '),
        "a mode label is in capital letters"
    );
    label
}

/// Returns the keys that move the selection from the current item.
fn navigation_hint(app: &AppState) -> &'static str {
    let hint = match (
        app.selected_tab_group_id().is_some(),
        app.dashboards.is_some(),
    ) {
        (true, true) => "Tab/⇧Tab dashboard, ←/→ switch tab, Enter enter, ↑/↓ navigate",
        (true, false) => "←/→ switch tab, Enter enter, ↑/↓ navigate",
        (false, true) => "Tab/⇧Tab dashboard, ↑/↓ navigate",
        (false, false) => "↑/↓ navigate",
    };
    debug_assert!(
        hint.ends_with("↑/↓ navigate"),
        "each hint names the arrow keys"
    );
    debug_assert!(
        hint.contains("Tab/⇧Tab") == app.dashboards.is_some(),
        "the dashboard keys show only with several dashboards"
    );
    hint
}

/// Builds the spans of the footer summary line.
fn footer_summary(app: &AppState, theme: &Theme) -> Vec<Span<'static>> {
    let errors = app
        .dashboard_panel_indices()
        .into_iter()
        .filter(|&index| {
            app.panels
                .get(index)
                .is_some_and(|panel| panel.last_error.is_some())
        })
        .count();
    let panel_count_display = if is_fullscreen(app) {
        "1 (Fullscreen)".to_string()
    } else {
        normal_panel_count(app)
    };

    let mut summary = vec![Span::raw(format!("Mode: {}", mode_label(app.mode)))];
    if app.recording.is_some() {
        summary.push(Span::styled(" REC", Style::default().fg(theme.error)));
    }
    summary.push(Span::raw(format!(
        " | Prom: {} ({}) | range={} step={:?} refresh={} | grid={} | panels={} (skipped {}) ",
        app.prometheus.base,
        backend_status_label(app.backend_status()),
        format_duration(app.range),
        app.default_intervals().step,
        format_duration(app.refresh_every),
        if app.autogrid_enabled { "on" } else { "off" },
        panel_count_display,
        app.skipped_panels,
    )));
    summary.push(Span::styled(
        format!("errors={errors}"),
        if errors > 0 {
            Style::default().fg(theme.error)
        } else {
            Style::default()
        },
    ));
    summary.push(Span::raw(format!(
        " | keys: {}, r refresh, e export, Ctrl+E record, +/- range, T theme, q quit, ? debug:{}",
        navigation_hint(app),
        if app.debug_bar { "on" } else { "off" }
    )));
    debug_assert!(
        (4..=5).contains(&summary.len()),
        "the summary has the mode, the state, the errors, the keys and the REC mark at most"
    );
    debug_assert!(
        summary
            .first()
            .is_some_and(|span| span.content.starts_with("Mode: ")),
        "the summary starts with the mode"
    );
    summary
}

/// Draws the search popup with the query and the items that match it.
fn render_search_popup(frame: &mut Frame, size: Rect, app: &AppState, theme: &Theme) {
    debug_assert!(app.mode == AppMode::Search, "the app is in the search mode");
    let area = centered_rect(60, 20, size);
    debug_assert!(
        super::layout::rect_inside(size, area),
        "the search popup is inside the frame"
    );
    let block = Block::default()
        .title(" Search Dashboard ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border_focused))
        .style(Style::default().fg(theme.text).bg(theme.surface));
    frame.render_widget(Clear, area); // Clear background
    frame.render_widget(block, area);

    let inner_area = area.inner(Margin {
        vertical: 1,
        horizontal: 1,
    });
    let [input_area, results_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(inner_area);

    // Input
    let input = Paragraph::new(format!("> {}", app.search_query))
        .style(Style::default().fg(app.theme.text));
    frame.render_widget(input, input_area);

    // Results
    let results: Vec<ListItem> = app
        .search_results
        .iter()
        .filter_map(|item| search_result_item(app, item))
        .collect();
    debug_assert!(
        results.len() <= app.search_results.len(),
        "each search result has one row or none"
    );
    let list = List::new(results)
        .highlight_style(
            Style::default()
                .fg(theme.selection_fg)
                .bg(theme.selection_bg)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let mut list_state = ratatui::widgets::ListState::default();
    if !app.search_results.is_empty() {
        list_state.select(Some(0));
    }
    frame.render_stateful_widget(list, results_area, &mut list_state);
}

/// Builds the list item for one search result.
fn search_result_item(app: &AppState, item: &DashboardItemId) -> Option<ListItem<'static>> {
    let row = match item {
        DashboardItemId::Row(row_id) => {
            let row = app.layout.row(*row_id)?;
            let marker = if row.collapsed { '▶' } else { '▼' };
            Some(ListItem::new(format!("{marker} {}", row.title)))
        }
        DashboardItemId::Panel(index) => {
            let panel = app.panels.get(*index)?;
            Some(ListItem::new(format!("• {}", panel.title)))
        }
        DashboardItemId::Tabs(group_id) => {
            let group = app.layout.tabs(*group_id)?;
            let title = group
                .active
                .and_then(|index| {
                    group
                        .tabs
                        .get(index)
                        .map(|tab| super::tab_title(&tab.title, index))
                })
                .unwrap_or_else(|| "No tabs".to_string());
            Some(ListItem::new(format!("▰ {title}")))
        }
    };
    debug_assert!(
        row.as_ref().is_none_or(|row| row.width() >= 2),
        "a result row has a marker and a space"
    );
    row
}

fn normal_panel_count(app: &AppState) -> String {
    app.panel_count_label()
}

pub(crate) fn render_row_header(
    frame: &mut Frame,
    rect: Rect,
    row: &DashboardRow,
    depth: usize,
    selected: bool,
    theme: &Theme,
) {
    debug_assert!(rect.height <= 1, "a row header is one row high");
    debug_assert!(
        depth <= crate::dashboard::MAX_LAYOUT_DEPTH,
        "the row is not deeper than MAX_LAYOUT_DEPTH"
    );
    let marker = if row.collapsed { '▶' } else { '▼' };
    let text = format!("{marker} {}{}", "  ".repeat(depth), row.title);
    let style = Style::default()
        .fg(if selected {
            theme.border_focused
        } else {
            theme.border
        })
        .add_modifier(if selected {
            Modifier::BOLD
        } else {
            Modifier::empty()
        });
    frame.render_widget(Paragraph::new(text).style(style), rect);
}

fn backend_status_label(status: BackendStatus) -> String {
    let label = match status {
        BackendStatus::Connecting => "connecting".to_string(),
        BackendStatus::Live => "live".to_string(),
        BackendStatus::Unreachable { failures: 1 } => "unreachable".to_string(),
        BackendStatus::Unreachable { failures } => format!("unreachable for {failures} refreshes"),
    };
    debug_assert!(
        label.starts_with(char::is_lowercase),
        "a status label starts with a small letter"
    );
    debug_assert!(
        label.starts_with("unreachable") == matches!(status, BackendStatus::Unreachable { .. }),
        "only an unreachable backend has an unreachable label"
    );
    label
}

/// Details behind the selected panel's title marker: a failed query of a
/// panel that still shows data, or Prometheus warnings. Without either, the
/// Prometheus infos, which have no marker.
fn selected_panel_notice(app: &AppState) -> Option<String> {
    let panel = app.panels.get(app.selected_panel_index()?)?;
    let notices = &panel.notices;
    let (kind, messages): (&str, Vec<&str>) = match &panel.last_error {
        Some(error) if !panel.series.is_empty() => ("", error.lines().collect()),
        Some(_) => return None,
        None if !notices.warnings.is_empty() => (
            "warning: ",
            notices.warnings.iter().map(String::as_str).collect(),
        ),
        None => ("info: ", notices.infos.iter().map(String::as_str).collect()),
    };
    debug_assert!(
        panel.last_error.is_none() || !panel.series.is_empty(),
        "only a failed panel that still shows data has an error notice"
    );
    let first = messages.first()?;
    let more = match messages.len() {
        1 => String::new(),
        count => format!(" (+{} more)", count - 1),
    };
    let notice = format!("{}: {kind}{first}{more}", panel.title);
    debug_assert!(
        notice.starts_with(&panel.title),
        "the notice starts with the panel title"
    );
    Some(notice)
}

/// The first `(name, text)` of `entries`, and a count of the others for the footer.
fn first_and_more<'a>(
    mut entries: impl Iterator<Item = (&'a str, &'a str)>,
) -> Option<(&'a str, &'a str, String)> {
    let (name, text) = entries.next()?;
    let more = match entries.count() {
        0 => String::new(),
        count => format!(" (+{count} more)"),
    };
    debug_assert!(
        more.is_empty() || (more.starts_with(" (+") && more.ends_with(" more)")),
        "the count of the other entries is empty or in parentheses"
    );
    Some((name, text, more))
}

fn build_footer_detail(app: &AppState) -> String {
    let mut parts = Vec::new();

    if matches!(app.mode, AppMode::Inspect | AppMode::FullscreenInspect)
        && let Some(cx) = app.cursor_x
    {
        let cursor_time = chrono::DateTime::from_timestamp(crate::num::f64_to_i64(cx), 0)
            .map(|dt| dt.format("%H:%M:%S").to_string())
            .unwrap_or_default();
        parts.push(format!("Cursor: {cursor_time}"));
    }

    if let Some(status) = app.annotations.footer_status() {
        parts.push(format!("Annotations: {status}"));
    }

    if let Some(notice) = selected_panel_notice(app) {
        parts.push(notice);
    }

    if let Some((name, error, more)) = first_and_more(app.variable_errors()) {
        parts.push(format!("Variable {name} failed: {error}{more}"));
    }
    if let Some((name, notice, more)) = first_and_more(app.variable_notices()) {
        parts.push(format!("Variable {name}: {notice}{more}"));
    }

    if let Some(status) = &app.export_status {
        parts.push(status.clone());
    }

    if app.debug_bar
        && let Some(p) = debug_panel(app)
    {
        let url = p.last_url.as_deref().unwrap_or("-");
        parts.push(format!(
            "last panel: {} | samples={} | url={}",
            p.title, p.last_samples, url
        ));
    }

    debug_assert!(parts.len() <= 7, "the detail has seven parts at most");
    let detail = parts.join(" | ");
    debug_assert!(
        detail.matches(" | ").count() >= parts.len().saturating_sub(1),
        "a separator goes between each two parts"
    );
    detail
}

/// Chooses the debug bar panel: the top-left grid panel, or else the first panel.
fn debug_panel(app: &AppState) -> Option<&PanelState> {
    let shown: Vec<&PanelState> = app
        .rendered_panel_indices()
        .into_iter()
        .filter_map(|index| app.panels.get(index))
        .collect();
    let gridded = shown.iter().any(|p| p.grid.is_some());
    let panel = if gridded {
        shown
            .iter()
            .copied()
            .filter_map(|p| p.grid.map(|g| ((g.y, g.x), p)))
            .min_by_key(|(key, _)| *key)
            .map(|(_, p)| p)
    } else {
        shown.first().copied()
    };
    debug_assert!(
        panel.is_some() == !shown.is_empty(),
        "a debug panel exists when a panel shows"
    );
    debug_assert!(
        !gridded || panel.is_some_and(|p| p.grid.is_some()),
        "on a grid, the debug panel has a grid position"
    );
    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::{GridUnit, PanelType, SeriesView, YAxisMode},
        export::ExportOptions,
        prom::PromClient,
        theme::Theme,
    };
    use ratatui::{Terminal, backend::TestBackend};

    fn test_app() -> AppState {
        AppState::new(
            PromClient::new("http://localhost:9090".to_string()),
            std::time::Duration::from_secs(300),
            std::time::Duration::from_secs(5),
            std::time::Duration::from_secs(1),
            "Test".to_string(),
            vec![],
            0,
            Theme::default(),
            "dashed-line".to_string(),
            ExportOptions::default(),
        )
    }

    fn graph_panel(title: &str) -> PanelState {
        PanelState {
            title: title.to_string(),
            exprs: vec![],
            legends: vec![],
            query_modes: vec![],
            series: vec![],
            last_error: None,
            last_url: None,
            last_samples: 0,
            grid: None,
            y_axis_mode: crate::app::YAxisMode::Auto,
            panel_type: crate::app::PanelType::Graph,
            thresholds: None,
            min: None,
            max: None,
            autogrid: None,
            display: crate::ui::DisplayFormat::default(),
            options: crate::app::PanelOptions::None,
            resolution: Default::default(),
            notices: Default::default(),
        }
    }

    fn nested_row_app() -> AppState {
        use crate::dashboard::{
            DashboardItemId, DashboardLayout, DashboardLayoutItem, DashboardRow, RowId,
        };

        let mut app = test_app();
        app.panels = vec![graph_panel("Visible child"), graph_panel("Collapsed child")];
        app.apply_layout(DashboardLayout::new(vec![DashboardLayoutItem::Row(
            DashboardRow::new(
                RowId::new(0),
                "Expanded",
                false,
                false,
                vec![
                    DashboardLayoutItem::Panel(0),
                    DashboardLayoutItem::Row(DashboardRow::new(
                        RowId::new(1),
                        "Nested",
                        true,
                        false,
                        vec![DashboardLayoutItem::Panel(1)],
                    )),
                ],
            ),
        )]));
        app.selected_item = Some(DashboardItemId::Row(RowId::new(0)));
        app
    }

    #[test]
    fn tabs_render_active_marker_focus_and_only_active_panel() {
        use crate::dashboard::{
            DashboardItemId, DashboardLayout, DashboardLayoutItem, DashboardTab, DashboardTabs,
            TabGroupId,
        };

        let id = TabGroupId::new(0);
        let mut app = test_app();
        app.view_end_ts = 1_783_080_000;
        app.panels = vec![graph_panel("CPU panel"), graph_panel("Memory panel")];
        app.apply_layout(DashboardLayout::new(vec![DashboardLayoutItem::Tabs(
            DashboardTabs::new(
                id,
                vec![
                    DashboardTab {
                        title: "CPU".into(),
                        children: vec![DashboardLayoutItem::Panel(0)],
                    },
                    DashboardTab {
                        title: "Memory".into(),
                        children: vec![DashboardLayoutItem::Panel(1)],
                    },
                ],
            ),
        )]));
        app.selected_item = Some(DashboardItemId::Tabs(id));
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        let text = terminal_text(&terminal);

        assert!(text.contains("* CPU Memory"));
        assert!(text.contains("CPU panel"));
        assert!(!text.contains("Memory panel"));
        let bar = visible_dashboard_rects(Rect::new(0, 0, 100, 40), &app)
            .into_iter()
            .find(|item| item.id == DashboardItemId::Tabs(id))
            .unwrap();
        let active_cell = terminal
            .backend()
            .buffer()
            .cell((bar.rect.x, bar.rect.y))
            .unwrap();
        assert!(active_cell.modifier.contains(Modifier::BOLD));
        assert!(active_cell.modifier.contains(Modifier::UNDERLINED));

        if let Ok(directory) = std::env::var("GRAFANA_TUI_TABS_CAPTURE_DIR") {
            let directory = std::path::PathBuf::from(directory).join("tabs-switch");
            std::fs::create_dir_all(&directory).unwrap();
            capture_buffer(&terminal, &directory.join("initial-100x40.json"));

            app.layout.set_active_tab(id, 1).unwrap();
            app.selected_item = Some(DashboardItemId::Tabs(id));
            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
            let switched = terminal_text(&terminal);
            assert!(switched.contains("CPU * Memory"));
            assert!(switched.contains("Memory panel"));
            assert!(!switched.contains("CPU panel"));
            capture_buffer(&terminal, &directory.join("switched-100x40.json"));

            app.enter_selected_tab();
            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
            assert_eq!(app.selected_item, Some(DashboardItemId::Panel(1)));
            capture_buffer(&terminal, &directory.join("entered-100x40.json"));
        }
    }

    #[test]
    fn tabs_render_empty_overflow_nested_and_scrolled_contracts() {
        use crate::dashboard::{
            DashboardItemId, DashboardLayout, DashboardLayoutItem, DashboardRow, DashboardTab,
            DashboardTabs, RowId, TabGroupId,
        };

        let mut empty = test_app();
        empty.view_end_ts = 1_783_080_000;
        empty.apply_layout(DashboardLayout::new(vec![
            DashboardLayoutItem::Tabs(DashboardTabs::new(TabGroupId::new(0), vec![])),
            DashboardLayoutItem::Tabs(DashboardTabs::new(
                TabGroupId::new(1),
                vec![DashboardTab {
                    title: "Empty".into(),
                    children: vec![],
                }],
            )),
        ]));
        let empty_text = draw_contract_capture(&mut empty, 40, 12, "tabs-empty");
        assert!(empty_text.contains("No tabs"));
        assert!(empty_text.contains("No supported panels in this tab"));

        let overflow_id = TabGroupId::new(2);
        let mut overflow = test_app();
        overflow.view_end_ts = 1_783_080_000;
        overflow.apply_layout(DashboardLayout::new(vec![DashboardLayoutItem::Tabs(
            DashboardTabs::new(
                overflow_id,
                ["Overview", "服务", "e\u{301}rrors", "Latency", "Final"]
                    .into_iter()
                    .map(|title| DashboardTab {
                        title: title.into(),
                        children: vec![],
                    })
                    .collect(),
            ),
        )]));
        overflow.layout.set_active_tab(overflow_id, 4).unwrap();
        overflow.selected_item = Some(DashboardItemId::Tabs(overflow_id));
        let overflow_text = draw_contract_capture(&mut overflow, 24, 12, "tabs-overflow");
        assert!(overflow_text.contains("<"));
        assert!(overflow_text.contains("* Final"));

        let outer_id = TabGroupId::new(3);
        let inner_id = TabGroupId::new(4);
        let mut nested = test_app();
        nested.view_end_ts = 1_783_080_000;
        nested.panels = vec![graph_panel("Inactive")];
        nested.apply_layout(DashboardLayout::new(vec![DashboardLayoutItem::Tabs(
            DashboardTabs::new(
                outer_id,
                vec![
                    DashboardTab {
                        title: "Nested".into(),
                        children: vec![DashboardLayoutItem::Tabs(DashboardTabs::new(
                            inner_id,
                            vec![
                                DashboardTab {
                                    title: "First".into(),
                                    children: vec![],
                                },
                                DashboardTab {
                                    title: "Second".into(),
                                    children: vec![DashboardLayoutItem::Row(DashboardRow::new(
                                        RowId::new(0),
                                        "Collapsed",
                                        true,
                                        false,
                                        vec![],
                                    ))],
                                },
                            ],
                        ))],
                    },
                    DashboardTab {
                        title: "Other".into(),
                        children: vec![DashboardLayoutItem::Panel(0)],
                    },
                ],
            ),
        )]));
        nested.layout.set_active_tab(inner_id, 1).unwrap();
        nested.selected_item = Some(DashboardItemId::Tabs(outer_id));
        let nested_text = draw_contract_capture(&mut nested, 100, 40, "tabs-nested");
        assert!(nested_text.contains("* Nested Other"));
        assert!(nested_text.contains("First * Second"));
        assert!(nested_text.contains('▶'));
        assert!(nested_text.contains("Collapsed"));
        assert!(!nested_text.contains("Inactive"));

        let scroll_id = TabGroupId::new(5);
        let mut scrolled = test_app();
        scrolled.view_end_ts = 1_783_080_000;
        scrolled.panels = vec![graph_panel("Above one"), graph_panel("Above two")];
        scrolled.apply_layout(DashboardLayout::new(vec![
            DashboardLayoutItem::Panel(0),
            DashboardLayoutItem::Panel(1),
            DashboardLayoutItem::Tabs(DashboardTabs::new(
                scroll_id,
                vec![DashboardTab {
                    title: "Below".into(),
                    children: vec![],
                }],
            )),
        ]));
        scrolled.selected_item = Some(DashboardItemId::Tabs(scroll_id));
        super::super::scroll_selected_into_view(Rect::new(0, 0, 100, 12), &mut scrolled);
        assert!(scrolled.vertical_scroll > 0);
        let scroll_text = draw_contract_capture(&mut scrolled, 100, 12, "tabs-scroll");
        assert!(scroll_text.contains("* Below"));
    }

    fn draw_contract_capture(app: &mut AppState, width: u16, height: u16, name: &str) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw_ui(frame, app)).unwrap();
        if let Ok(root) = std::env::var("GRAFANA_TUI_TABS_CAPTURE_DIR") {
            let directory = std::path::PathBuf::from(root).join(name);
            std::fs::create_dir_all(&directory).unwrap();
            capture_buffer(
                &terminal,
                &directory.join(format!("{name}-{width}x{height}.json")),
            );
        }
        terminal_text(&terminal)
    }

    fn capture_buffer(terminal: &Terminal<TestBackend>, path: &std::path::Path) {
        let buffer = terminal.backend().buffer();
        let cells = (0..buffer.area.height)
            .flat_map(|y| {
                (0..buffer.area.width).map(move |x| {
                    let cell = buffer.cell((x, y)).unwrap();
                    let modifiers = [
                        (Modifier::BOLD, "bold"),
                        (Modifier::DIM, "dim"),
                        (Modifier::ITALIC, "italic"),
                        (Modifier::UNDERLINED, "underlined"),
                        (Modifier::REVERSED, "reversed"),
                        (Modifier::CROSSED_OUT, "crossed_out"),
                    ]
                    .into_iter()
                    .filter_map(|(flag, name)| cell.modifier.contains(flag).then_some(name))
                    .collect::<Vec<_>>();
                    serde_json::json!({
                        "x": x,
                        "y": y,
                        "symbol": cell.symbol(),
                        "fg": test_color_hex(cell.fg, "#d0d0d0"),
                        "bg": test_color_hex(cell.bg, "#101010"),
                        "modifiers": modifiers,
                    })
                })
            })
            .collect::<Vec<_>>();
        let capture = serde_json::json!({
            "version": 1,
            "width": buffer.area.width,
            "height": buffer.area.height,
            "cell_width": 8,
            "cell_height": 16,
            "default_fg": "#d0d0d0",
            "default_bg": "#101010",
            "cells": cells,
            "cursor": serde_json::Value::Null,
        });
        std::fs::write(path, serde_json::to_vec_pretty(&capture).unwrap()).unwrap();
    }

    fn test_color_hex(color: Color, reset: &str) -> String {
        let (red, green, blue) = match color {
            Color::Reset => return reset.to_owned(),
            Color::Black => (0, 0, 0),
            Color::Red => (128, 0, 0),
            Color::Green => (0, 128, 0),
            Color::Yellow => (128, 128, 0),
            Color::Blue => (0, 0, 128),
            Color::Magenta => (128, 0, 128),
            Color::Cyan => (0, 128, 128),
            Color::Gray => (192, 192, 192),
            Color::DarkGray => (128, 128, 128),
            Color::LightRed => (255, 0, 0),
            Color::LightGreen => (0, 255, 0),
            Color::LightYellow => (255, 255, 0),
            Color::LightBlue => (0, 0, 255),
            Color::LightMagenta => (255, 0, 255),
            Color::LightCyan => (0, 255, 255),
            Color::White => (255, 255, 255),
            Color::Rgb(red, green, blue) => (red, green, blue),
            Color::Indexed(index) if index < 16 => {
                const ANSI: [(u8, u8, u8); 16] = [
                    (0, 0, 0),
                    (128, 0, 0),
                    (0, 128, 0),
                    (128, 128, 0),
                    (0, 0, 128),
                    (128, 0, 128),
                    (0, 128, 128),
                    (192, 192, 192),
                    (128, 128, 128),
                    (255, 0, 0),
                    (0, 255, 0),
                    (255, 255, 0),
                    (0, 0, 255),
                    (255, 0, 255),
                    (0, 255, 255),
                    (255, 255, 255),
                ];
                ANSI[usize::from(index)]
            }
            Color::Indexed(index @ 16..=231) => {
                const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
                let cube = index - 16;
                (
                    LEVELS[usize::from(cube / 36)],
                    LEVELS[usize::from((cube / 6) % 6)],
                    LEVELS[usize::from(cube % 6)],
                )
            }
            Color::Indexed(index) => {
                let gray = 8 + (index - 232) * 10;
                (gray, gray, gray)
            }
        };
        format!("#{red:02x}{green:02x}{blue:02x}")
    }

    fn v2_compatibility_app() -> AppState {
        v2_example_app("grafana_v2_compatibility.json")
    }

    /// Loads an example dashboard with its imported layout and a mock series per panel.
    fn v2_example_app(name: &str) -> AppState {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .join("dashboards")
            .join(name);
        let dashboard = crate::grafana::load_grafana_dashboard(&path).unwrap();
        let skipped_panels = dashboard.skipped_panels;
        let title = dashboard.title;
        let layout = dashboard.layout;
        let panels = dashboard
            .queries
            .into_iter()
            .map(|panel| {
                let series = match panel.panel_type {
                    PanelType::Graph => vec![SeriesView {
                        name: "200".to_string(),
                        value: Some(4.0),
                        points: vec![
                            (1_699_999_940.0, 1.0),
                            (1_699_999_970.0, 3.0),
                            (1_700_000_000.0, 4.0),
                        ],
                        visible: true,
                    }],
                    _ => vec![SeriesView {
                        name: "Memory".to_string(),
                        value: Some(128.0),
                        points: vec![
                            (1_699_999_940.0, 120.0),
                            (1_699_999_970.0, 124.0),
                            (1_700_000_000.0, 128.0),
                        ],
                        visible: true,
                    }],
                };
                PanelState {
                    title: panel.title,
                    exprs: panel.exprs,
                    legends: panel.legends,
                    query_modes: panel.query_modes,
                    series,
                    last_error: None,
                    last_url: None,
                    last_samples: 3,
                    grid: panel.grid.map(|grid| GridUnit {
                        x: grid.x,
                        y: grid.y,
                        w: grid.w,
                        h: grid.h,
                    }),
                    y_axis_mode: YAxisMode::Auto,
                    panel_type: panel.panel_type,
                    thresholds: panel.thresholds,
                    min: panel.min,
                    max: panel.max,
                    autogrid: panel.autogrid,
                    display: panel.display,
                    options: panel.options,
                    resolution: panel.resolution,
                    notices: Default::default(),
                }
            })
            .collect();
        let mut app = AppState::new(
            PromClient::new("http://127.0.0.1:9".to_string()),
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(5),
            std::time::Duration::from_secs(5),
            format!("{title} (imported)"),
            panels,
            skipped_panels,
            Theme::default(),
            "dashed-line".to_string(),
            ExportOptions::default(),
        );
        app.apply_layout(layout);
        app.view_end_ts = 1_700_000_000;
        app
    }

    #[tokio::test]
    async fn title_bar_shows_why_tls_failed() {
        use crate::prom::tls_tests::{TestCa, mtls_prometheus};
        let (server_ca, client_ca) = (TestCa::new("server CA"), TestCa::new("client CA"));
        let (url, _) = mtls_prometheus(&server_ca.server_cert(), &client_ca).await;
        let mut panel = graph_panel("Up");
        panel.exprs = vec!["up".to_string()];
        panel.legends = vec![None];
        panel.query_modes = vec![crate::app::QueryMode::Instant];
        let mut app = AppState::new(
            PromClient::new(url),
            std::time::Duration::from_secs(300),
            std::time::Duration::from_secs(5),
            std::time::Duration::from_secs(1),
            "Test".to_string(),
            vec![panel],
            0,
            Theme::default(),
            "dashed-line".to_string(),
            ExportOptions::default(),
        );
        app.refresh().await.unwrap();
        let mut terminal = Terminal::new(TestBackend::new(160, 20)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        assert!(
            terminal_text(&terminal).contains("✗ Prometheus unreachable (TLS: unknown issuer)"),
            "{}",
            terminal_text(&terminal)
        );
    }

    fn terminal_text(terminal: &Terminal<TestBackend>) -> String {
        let buffer = terminal.backend().buffer();
        let area = buffer.area;
        (area.y..area.bottom())
            .map(|y| {
                (area.x..area.right())
                    .map(|x| buffer.cell((x, y)).unwrap().symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn rect_text(terminal: &Terminal<TestBackend>, rect: Rect) -> String {
        let buffer = terminal.backend().buffer();
        (rect.y..rect.bottom())
            .map(|y| {
                (rect.x..rect.right())
                    .map(|x| buffer.cell((x, y)).unwrap().symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn gauges_render_non_finite_values_without_panicking() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut app = test_app();
            let mut panel = graph_panel("Ratio");
            panel.panel_type = PanelType::Gauge;
            panel.last_url = Some("http://localhost:9090/api/v1/query".to_string());
            panel.series = vec![SeriesView {
                name: "ratio".to_string(),
                value: Some(value),
                points: vec![],
                visible: true,
            }];
            app.panels = vec![panel];
            app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
            let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();

            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        }
    }

    fn panel_with_data(title: &str) -> PanelState {
        let mut panel = graph_panel(title);
        panel.exprs = vec!["up".to_string()];
        panel.last_url = Some("http://localhost:9090/api/v1/query_range".to_string());
        panel.series = vec![SeriesView {
            name: "api".to_string(),
            value: Some(1.0),
            points: vec![(1_699_999_700.0, 1.0), (1_700_000_000.0, 1.0)],
            visible: true,
        }];
        panel
    }

    #[test]
    fn stale_panels_keep_their_chart_and_explain_in_the_footer() {
        let mut app = test_app();
        let mut panel = panel_with_data("Requests");
        panel.last_error = Some("query_range failed for `up`: request failed".to_string());
        panel.notices.stale = true;
        app.panels = vec![panel];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        app.view_end_ts = 1_700_000_000;
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("Requests ⚠ stale: queries failed"), "{text}");
        assert!(!text.contains("ERROR"));
        assert!(text.contains("Requests: query_range failed for `up`: request failed"));
    }

    #[test]
    fn panels_with_warnings_show_a_marker_and_the_first_warning() {
        let mut app = test_app();
        let mut panel = panel_with_data("Requests");
        panel.notices.warnings = vec!["partial response".to_string(), "second".to_string()];
        app.panels = vec![panel];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        app.view_end_ts = 1_700_000_000;
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("Requests ⚠ warning"), "{text}");
        assert!(text.contains("Requests: warning: partial response (+1 more)"));
    }

    #[test]
    fn prometheus_infos_show_in_the_footer_without_a_marker() {
        let mut app = test_app();
        let mut panel = panel_with_data("Requests");
        panel.notices.infos = vec!["metric might not be a counter".to_string()];
        app.panels = vec![panel];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        app.view_end_ts = 1_700_000_000;
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(!text.contains('⚠'), "{text}");
        assert!(text.contains("Requests: info: metric might not be a counter"));

        // Warnings come first, and keep the marker.
        app.panels[0].notices.warnings = vec!["partial response".to_string()];
        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        let text = terminal_text(&terminal);
        assert!(text.contains("Requests ⚠ warning"), "{text}");
        assert!(text.contains("Requests: warning: partial response"));
    }

    #[tokio::test]
    async fn several_dashboards_show_the_active_title_and_a_pinned_bar() {
        use crate::app::dashboard_test_support::{dashboards_app, v2_dashboard};
        let nodes = v2_dashboard("Ops / Nodes", "30s", "up", "label_values(up, instance)");
        let consul = v2_dashboard("Ops / Consul", "30s", "up", "label_values(up, instance)");
        let mut app = dashboards_app("http://127.0.0.1:9", &[&nodes, &consul]);
        app.cycle_dashboard(1).unwrap();
        app.vertical_scroll = 3;
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("Ops / Consul (imported)"), "{text}");
        assert!(
            text.contains("Nodes") && text.contains("* Consul"),
            "{text}"
        );
        assert!(text.contains("Tab/⇧Tab dashboard"), "{text}");
    }

    #[test]
    fn legends_count_what_does_not_fit_and_show_everything_fullscreen() {
        let mut app = test_app();
        let mut panel = panel_with_data("Allocations running per client");
        let points = panel.series[0].points.clone();
        panel.series = (1..=10)
            .map(|index| SeriesView {
                name: format!("nomad-client-{index}"),
                value: Some(index as f64),
                points: points.clone(),
                visible: true,
            })
            .collect();
        app.panels = vec![panel];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        app.view_end_ts = 1_700_000_000;
        let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
        let shown = |text: &str| {
            (1..=10)
                .filter(|index| text.contains(&format!("nomad-client-{index} (")))
                .count()
        };

        // In the grid, the legend says how many entries it left out.
        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        let text = terminal_text(&terminal);
        let left_out = 10 - shown(&text);
        assert!(left_out > 0, "{text}");
        assert!(text.contains(&format!("+{left_out} more")), "{text}");

        // Fullscreen, there is room for all ten.
        app.mode = AppMode::Fullscreen;
        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        let text = terminal_text(&terminal);
        assert_eq!(shown(&text), 10, "{text}");
        assert!(!text.contains(" more"), "{text}");
    }

    #[test]
    fn narrow_panels_shorten_the_title_to_keep_the_notice() {
        let mut app = test_app();
        let mut panel = panel_with_data("Upstream connect failures / timeouts");
        panel.notices.warnings = vec!["partial response".to_string()];
        app.panels = vec![panel];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        app.view_end_ts = 1_700_000_000;
        let mut terminal = Terminal::new(TestBackend::new(70, 20)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("┌Upstream"), "{text}");
        assert!(text.contains("… ⚠ warning┐"), "{text}");
    }

    #[test]
    fn empty_panels_show_the_dashboard_no_value_text() {
        for panel_type in [crate::app::PanelType::Table, crate::app::PanelType::Graph] {
            let mut app = test_app();
            let mut panel = graph_panel("Active alerts");
            panel.panel_type = panel_type;
            panel.exprs = vec!["ALERTS".to_string()];
            panel.last_url = Some("http://localhost:9090/api/v1/query".to_string());
            app.panels = vec![panel];
            app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();

            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
            assert!(
                terminal_text(&terminal).contains("No data"),
                "{panel_type:?}: {}",
                terminal_text(&terminal)
            );

            app.panels[0].display.no_value = Some("none (healthy)".to_string());
            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
            let text = terminal_text(&terminal);
            assert!(text.contains("none (healthy)"), "{panel_type:?}: {text}");
            assert!(!text.contains("No data"), "{panel_type:?}: {text}");
        }
    }

    #[test]
    fn panels_show_loading_until_their_first_fetch_finishes() {
        let mut app = test_app();
        let mut panel = graph_panel("Requests");
        panel.exprs = vec!["up".to_string()];
        app.panels = vec![panel];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        let text = terminal_text(&terminal);
        assert!(text.contains("Loading…"), "{text}");
        assert!(text.contains("◌ connecting"));
        assert!(text.contains("Prom: http://localhost:9090 (connecting)"));

        app.panels[0].last_url = Some("http://localhost:9090/api/v1/query".to_string());
        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        assert!(!terminal_text(&terminal).contains("Loading…"));
    }

    #[test]
    fn rows_render_disclosures_indentation_selection_and_visible_count() {
        let mut app = nested_row_app();
        let row_rects =
            super::super::layout::visible_dashboard_rects(Rect::new(0, 0, 100, 40), &app);
        let expanded = row_rects[0].rect;
        let nested = row_rects[2].rect;
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("▼ Expanded"));
        assert!(text.contains("▶   Nested"));
        assert!(text.contains("Visible child"));
        assert!(!text.contains("Collapsed child"));
        assert!(text.contains("panels=1/2"));
        assert_eq!(
            terminal
                .backend()
                .buffer()
                .cell((expanded.x, expanded.y))
                .unwrap()
                .fg,
            app.theme.border_focused
        );
        assert_eq!(
            terminal
                .backend()
                .buffer()
                .cell((nested.x, nested.y))
                .unwrap()
                .fg,
            app.theme.border
        );
    }

    #[test]
    fn row_free_dashboard_uses_legacy_count_without_fraction() {
        let mut app = test_app();
        app.panels = vec![graph_panel("CPU"), graph_panel("Memory")];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(2));
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("panels=2"));
        assert!(!text.contains("panels=2/2"));
        assert!(!text.contains('▼'));
        assert!(!text.contains('▶'));
    }

    #[test]
    fn structurally_flat_layout_growth_uses_rendered_panel_count() {
        let mut app = test_app();
        app.panels = vec![graph_panel("CPU")];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(1));
        app.panels.push(graph_panel("Memory"));
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = terminal_text(&terminal);
        assert!(text.contains("panels=2"));
        assert!(!text.contains("panels=1/2"));
        assert!(text.contains("CPU"));
        assert!(text.contains("Memory"));
    }

    #[test]
    fn row_search_overlay_renders_visible_row_candidate_at_narrow_viewport() {
        let mut app = nested_row_app();
        app.mode = AppMode::Search;
        app.search_query = "Expanded".to_string();
        app.search_results = vec![crate::dashboard::DashboardItemId::Row(
            crate::dashboard::RowId::new(0),
        )];
        let size = Rect::new(0, 0, 72, 24);
        let overlay = centered_rect(60, 20, size);
        let mut terminal = Terminal::new(TestBackend::new(size.width, size.height)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let text = rect_text(&terminal, overlay);
        assert!(text.contains("Search Dashboard"));
        assert!(text.contains("> Expanded"));
        assert!(text.contains("▼ Expanded"));
    }

    #[test]
    fn v2_example_fixed_grid_renders_at_supported_viewports() {
        for (width, height) in [(120, 30), (80, 24)] {
            let mut app = v2_compatibility_app();
            assert_eq!(app.panels.len(), 2);
            assert_eq!(app.selected_panel_index(), Some(0));
            assert_eq!(app.skipped_panels, 0);
            assert_eq!(app.panels[0].panel_type, PanelType::Graph);
            assert_eq!(app.panels[1].panel_type, PanelType::Stat);
            assert_eq!(
                app.panels[0]
                    .grid
                    .map(|grid| (grid.x, grid.y, grid.w, grid.h)),
                Some((0, 0, 16, 8))
            );
            assert_eq!(
                app.panels[1]
                    .grid
                    .map(|grid| (grid.x, grid.y, grid.w, grid.h)),
                Some((16, 0, 8, 8))
            );

            let rects = crate::ui::visible_panel_rects(Rect::new(0, 0, width, height), &app);
            assert_eq!(rects.len(), 2);
            assert_eq!((rects[0].1, rects[1].1), (0, 1));
            let (left, right) = (rects[0].0, rects[1].0);
            assert_eq!(left.y, right.y);
            assert_eq!(left.height, right.height);
            assert_eq!(left.width, right.width * 2);
            assert!(left.right() <= right.x);

            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
            let text = terminal_text(&terminal);
            assert!(text.contains("HTTP Request Rate by Status Code"));
            assert!(text.contains("Process Resident"));
            assert!(text.contains("panels=2 (skipped 0)"));
            assert!(!text.contains("No panels"));
            assert!(!text.contains("panic"));
            assert_eq!(
                terminal
                    .backend()
                    .buffer()
                    .cell((left.x, left.y))
                    .unwrap()
                    .fg,
                app.theme.border_focused
            );
            assert_eq!(
                terminal
                    .backend()
                    .buffer()
                    .cell((right.x, right.y))
                    .unwrap()
                    .fg,
                app.theme.border
            );
        }
    }

    #[test]
    fn theme_background_fills_every_cell_including_popups() {
        let mut app = test_app();
        app.panels = vec![graph_panel("cpu")];
        app.layout = crate::dashboard::DashboardLayout::flat(1);
        app.theme = crate::theme::builtin("solarized-light").unwrap();
        app.mode = AppMode::Search;
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let popup = centered_rect(60, 20, Rect::new(0, 0, 100, 30));
        let buffer = terminal.backend().buffer();
        for y in 0..30 {
            for x in 0..100 {
                let expected = if popup.contains(Position::new(x, y)) {
                    app.theme.surface
                } else {
                    app.theme.background
                };
                assert_eq!(buffer[(x, y)].bg, expected, "cell ({x}, {y})");
            }
        }
    }

    #[test]
    fn every_panel_type_keeps_the_theme_background() {
        for dashboard in ["all_visualizations.json", "thresholds_demo.json"] {
            let mut app = v2_example_app(dashboard);
            app.theme = crate::theme::builtin("solarized-light").unwrap();
            let mut terminal = Terminal::new(TestBackend::new(160, 60)).unwrap();

            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

            let buffer = terminal.backend().buffer();
            for (index, cell) in buffer.content().iter().enumerate() {
                assert_ne!(
                    cell.bg,
                    Color::Reset,
                    "{dashboard}: cell ({}, {}) shows the terminal background",
                    index % 160,
                    index / 160
                );
            }
        }
    }

    #[test]
    fn transparent_background_leaves_the_terminal_background() {
        let mut app = test_app();
        app.theme = crate::theme::builtin("solarized-light").unwrap();
        app.transparent_background = true;
        let mut terminal = Terminal::new(TestBackend::new(140, 20)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        let buffer = terminal.backend().buffer();
        assert!(buffer.content().iter().all(|cell| cell.bg == Color::Reset));
        assert_eq!(buffer[(0, 0)].fg, app.theme.border);
        // Block titles inherit the border style unless they set their own.
        let title = (0..140)
            .find(|&x| buffer[(x, 0)].symbol() == "T")
            .expect("title bar text");
        assert_eq!(buffer[(title, 0)].fg, app.theme.text);
    }

    #[test]
    fn export_status_stays_visible_in_a_narrow_footer() {
        let mut app = v2_compatibility_app();
        app.export_status = Some("Export failed: disk full".to_string());
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();

        assert!(terminal_text(&terminal).contains("Export failed: disk full"));
    }

    #[test]
    fn v2_example_auto_grid_reflows_at_supported_viewports() {
        for (width, height, columns) in [(120, 30, 2), (80, 24, 1)] {
            let mut app = v2_example_app("grafana_v2_autogrid.json");
            assert_eq!(app.panels.len(), 5);
            assert!(app.panels.iter().all(|panel| panel.grid.is_none()));

            let rects = crate::ui::visible_panel_rects(Rect::new(0, 0, width, height), &app);
            let first_row: Vec<_> = rects
                .iter()
                .filter(|(rect, _)| rect.y == rects[0].0.y)
                .collect();
            assert_eq!(first_row.len(), columns, "{width}x{height}");
            assert_eq!(rects[0].1, 0);
            assert!(rects.windows(2).all(|pair| pair[0].1 < pair[1].1));

            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
            let text = terminal_text(&terminal);
            let titles_share_a_line = text
                .lines()
                .any(|line| line.contains("Targets up") && line.contains("Request rate"));
            assert_eq!(titles_share_a_line, columns > 1, "{text}");
            assert!(text.contains("panels=5 (skipped 0)"), "{text}");
            assert!(!text.contains("No panels"));
        }
    }

    #[test]
    fn draw_caches_only_selected_panels_active_filtered_cluster() {
        let mut cpu_deploy = crate::annotations::test_event_at(50.0, "cpu deploy");
        cpu_deploy.tags = vec!["deploy".to_string()];
        cpu_deploy.target = crate::annotations::AnnotationTarget::PanelTitles(
            ["CPU".to_string()].into_iter().collect(),
        );
        let mut cpu_incident = crate::annotations::test_event_at(50.0, "cpu incident");
        cpu_incident.tags = vec!["incident".to_string()];
        cpu_incident.target = crate::annotations::AnnotationTarget::PanelTitles(
            ["CPU".to_string()].into_iter().collect(),
        );
        let mut memory_incident = crate::annotations::test_event_at(50.0, "memory incident");
        memory_incident.tags = vec!["incident".to_string()];
        memory_incident.target = crate::annotations::AnnotationTarget::PanelTitles(
            ["Memory".to_string()].into_iter().collect(),
        );
        let mut app = test_app();
        app.panels = vec![graph_panel("CPU"), graph_panel("Memory")];
        app.apply_layout(crate::dashboard::DashboardLayout::flat(app.panels.len()));
        app.view_end_ts = 100;
        app.range = std::time::Duration::from_secs(100);
        app.mode = AppMode::Inspect;
        app.cursor_x = Some(50.0);
        app.annotations = crate::annotations::AnnotationState::from_events_for_test(vec![
            cpu_deploy,
            cpu_incident,
            memory_incident,
        ]);
        app.annotations
            .set_filter(crate::annotations::TagFilter::from_selected([
                "deploy".to_string()
            ]));
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();

        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        assert_eq!(
            app.rendered_annotation_cluster
                .as_ref()
                .unwrap()
                .iter()
                .map(|event| event.text.as_str())
                .collect::<Vec<_>>(),
            vec!["cpu deploy"]
        );

        app.selected_item = Some(crate::dashboard::DashboardItemId::Panel(1));
        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        assert!(app.rendered_annotation_cluster.is_none());

        let mut memory_deploy = crate::annotations::test_event_at(50.0, "memory deploy");
        memory_deploy.tags = vec!["deploy".to_string()];
        memory_deploy.target = crate::annotations::AnnotationTarget::PanelTitles(
            ["Memory".to_string()].into_iter().collect(),
        );
        app.annotations =
            crate::annotations::AnnotationState::from_events_for_test(vec![memory_deploy]);
        app.panels[1].panel_type = crate::app::PanelType::Unknown;
        terminal.draw(|frame| draw_ui(frame, &mut app)).unwrap();
        assert!(app.rendered_annotation_cluster.is_none());
    }

    #[test]
    fn footer_composes_annotation_warning_with_export_and_inspect_status() {
        let mut app = test_app();
        app.export_status = Some("Exported frame.svg".to_string());
        app.mode = AppMode::Inspect;
        app.cursor_x = Some(1_700_000_000.0);
        app.annotations =
            crate::annotations::AnnotationState::warning_for_test("events.jsonl:2: invalid time");

        let detail = build_footer_detail(&app);

        assert!(detail.contains("Cursor:"));
        assert!(detail.contains("Annotations: events.jsonl:2: invalid time"));
        assert!(detail.contains("Exported frame.svg"));
    }

    #[test]
    fn footer_composes_annotation_warning_with_sorted_filter_summary() {
        let mut event = crate::annotations::test_event_at(10.0, "deploy");
        event.target = crate::annotations::AnnotationTarget::PanelTitles(
            ["CPU".to_string()].into_iter().collect(),
        );
        let mut app = test_app();
        app.annotations = crate::annotations::AnnotationState::from_events_for_test(vec![event]);
        app.annotations
            .reconcile_targets(&["CPU".to_string(), "CPU".to_string()]);
        app.annotations
            .set_filter(crate::annotations::TagFilter::from_selected([
                "incident".to_string(),
                "deploy".to_string(),
            ]));

        assert_eq!(
            build_footer_detail(&app),
            "Annotations: target \"CPU\" matches 2 graph/timeseries panels; applied to all | tags deploy|incident"
        );
    }

    #[test]
    fn footer_omits_annotation_status_when_disabled() {
        let app = test_app();
        assert!(!build_footer_detail(&app).contains("Annotations:"));
    }
}
