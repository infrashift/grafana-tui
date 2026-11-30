---
title: Grafana Dashboard JSON Compatibility
description: Field-by-field support for Grafana dashboard JSON.
---

This document provides a comprehensive feature-parity table between the
[Grafana dashboard JSON models](https://grafana.com/docs/grafana/latest/visualizations/dashboards/build-dashboards/view-dashboard-json-model/)
and what grafana-tui currently supports.

> **Snapshot**: grafana-tui `main` after v0.1.12, with Grafana V2 support. The roadmap prioritizes Grafana parity first,
> then user-visible product value. See the [roadmap](https://github.com/infrashift/grafana-tui/blob/main/ROADMAP.md) for milestone
> slices built from this compatibility ladder.

**Legend**:
- ✅ **Supported** — Fully implemented; it works
- 🔶 **Partial** — Partially implemented or with limitations
- ❌ **Not Implemented** — Recognized but not yet functional
- ⛔ **Not Applicable** — Not possible in a TUI (e.g., browser-only features)

---

## Dashboard Schema Models

grafana-tui imports the non-resource Classic JSON model and Grafana 13's V2
Resource model, as JSON or YAML. Both share one importer, so the field tables
after this section apply to V2 panels, queries, and variables too. See the
[dashboard import guide](/grafana-tui/grafana-dashboard-import/) for export steps.

| Model | Status | Notes |
|---|---|---|
| Classic JSON | ✅ Supported | Accepted by `--grafana-json`; the remaining tables describe support for its fields |
| V2 Resource JSON | ✅ Supported | Exact `dashboard.grafana.app/v2` resources, Grafana 13's default export |
| V2 Resource YAML | ✅ Supported | The same resources, read from `.yaml`/`.yml` files |
| V2 alpha/beta resources | ❌ Not Implemented | `dashboard.grafana.app/v2alpha1` and `v2beta1`, exported by Grafana 12, are rejected; export those as Classic JSON |
| V1 Resource JSON | ❌ Not Implemented | The Kubernetes-style `dashboard.grafana.app/v1` resource envelope is not accepted |

### V2 Resource Fields

| V2 field or behavior | Status | Notes |
|---|---|---|
| Exact `apiVersion: dashboard.grafana.app/v2` | ✅ Supported | Other resource versions are rejected |
| Grafana 13 **Export as code** and API output | ✅ Supported | Absent or `null` lists and objects (`links`, `transformations`, `options`, `overrides`, `variables`, …) are treated as empty, as Grafana's API serializes them |
| **Share dashboard with another instance** exports | ✅ Supported | Queries without a `datasource` use the configured Prometheus; cleared query variable selections resolve dynamically |
| `spec.layout.kind: GridLayout` | ✅ Supported | `GridLayoutItem` coordinates map to grafana-tui's fixed 24-column grid |
| `spec.layout.kind: AutoGridLayout` | ✅ Supported | Panels flow row-major into equal-width columns that reflow with the terminal width; see [auto grid sizing](/grafana-tui/grafana-dashboard-import/#auto-grid-layouts) |
| `AutoGridLayout` `maxColumnCount`, `columnWidthMode`/`columnWidth`, `rowHeightMode`/`rowHeight` | ✅ Supported | Grafana's named and custom pixel sizes are converted to terminal cells and grid rows |
| `AutoGridLayout` `fillScreen`, `fitContent`, min/max height modes | ⛔ Not Applicable | Accepted and ignored |
| `spec.layout.kind: RowsLayout` | ✅ Supported | Rows nest any layout and preserve titles, collapsed state, and hidden-header transparency |
| `RowsLayoutRow.spec.fillScreen` | ⛔ Not Applicable | Accepted and ignored; terminal rows size to their content |
| `spec.layout.kind: TabsLayout` | ✅ Supported | Tabs nest any layout and show one active tab per group |
| `repeat` on grid items, auto grid items, rows, and tabs | ✅ Supported | Expanded once per selected value of the variable, with each copy's title and queries using its value; see [repeats](/grafana-tui/grafana-dashboard-import/#repeats) |
| `GridLayoutItem` `repeat.direction` and `repeat.maxPerRow` | ✅ Supported | Horizontal copies share the full grid width, up to `maxPerRow` (default 4) per row; vertical copies stack; panels below move down |
| `conditionalRendering` on rows, tabs, and auto grid items | ✅ Supported | Variable, data, and time range conditions show or hide items as variables, data, and the range change; see [conditional rendering](/grafana-tui/grafana-dashboard-import/#conditional-rendering) |
| Row and tab `variables` | ✅ Supported | Apply to the row or tab and everything inside it, shadowing dashboard variables; query variables resolve per row or tab copy; see [row and tab variables](/grafana-tui/grafana-dashboard-import/#row-and-tab-variables) |
| Top-level `spec.variables` | 🔶 Partial | Query, custom, constant, text, interval, datasource, group-by, and switch variables map to grafana-tui variables; ad hoc filters emit diagnostics |
| `spec.timeSettings.autoRefresh` | ✅ Supported | Used as the dashboard refresh interval |
| `data.spec.queryOptions` `interval`, `maxDataPoints` | ✅ Supported | As for Classic panel `interval` and `maxDataPoints`; a query's `interval` sets its min step |
| `spec.timeSettings` `from`, `to`, `timezone` | ❌ Not Implemented | As for Classic `time` and `timezone`: use `--range`; times display in UTC |
| Inline `Panel` elements | ✅ Supported | Supported panel visualization groups map through the Classic-equivalent importer |
| Prometheus `PanelQuery` queries | ✅ Supported | `prometheus`, `grafana-amazonprometheus-datasource`, and `grafana-azureprometheus-datasource` query groups are imported; other datasources emit import diagnostics and are skipped |
| `vizConfig.spec.fieldConfig` | 🔶 Partial | The supported Classic-equivalent field configuration subset applies |
| `LibraryPanel` elements | ❌ Not Implemented | Exports reference library panels by uid only; they are skipped with a diagnostic. Export with **Share dashboard with another instance** enabled to inline them |
| `spec.annotations` | ❌ Not Implemented | As for Classic `annotations`; grafana-tui's external annotation sources are separate |

Grafana's V2 schema also includes settings for its browser editor and other
datasources. grafana-tui ignores the settings that this page does not list. Use a Classic export for
dashboards from Grafana 12, whose V2 resources are `v2alpha1` or `v2beta1`.

---

## Dashboard-Level Properties

| JSON Field | Status | Notes |
|---|---|---|
| `title` | ✅ Supported | Displayed in the title bar |
| `uid` | ❌ Not Implemented | Not used (not needed for local JSON import) |
| `id` | ❌ Not Implemented | Not used |
| `version` | ❌ Not Implemented | Not used |
| `tags` | ❌ Not Implemented | Ignored |
| `timezone` | ❌ Not Implemented | All timestamps displayed in UTC |
| `editable` | ⛔ Not Applicable | grafana-tui is read-only |
| `style` | ⛔ Not Applicable | TUI has its own theme system |
| `schemaVersion` | ❌ Not Implemented | Not validated |
| `refresh` | ✅ Supported | Used as the default data refresh interval; overridden by config or `--refresh-rate` |
| `time` | ❌ Not Implemented | Uses `--range` CLI option instead |
| `time.from` / `time.to` | ❌ Not Implemented | Uses `--range` CLI option instead |
| `fiscalYearStartMonth` | ⛔ Not Applicable | |
| `liveNow` | ❌ Not Implemented | Uses `0` key to reset to live instead |
| `weekStart` | ⛔ Not Applicable | |

---

## Panels

### Panel Types

| Panel Type | Status | Notes |
|---|---|---|
| `graph` (legacy) | ✅ Supported | Rendered as a line chart (Braille markers) |
| `timeseries` | ✅ Supported | Mapped to graph renderer |
| `stat` | ✅ Supported | Big value + sparkline |
| `gauge` | ✅ Supported | Horizontal gauge bar |
| `bargauge` | ✅ Supported | Vertical bar chart |
| `table` | ✅ Supported | Two-column table (Series, Value) |
| `heatmap` | ✅ Supported | Character-based block heatmap |
| `row` | ✅ Supported | Headers, nested rows, and collapsed state are rendered and interactive |
| `text` | ❌ Not Implemented | Skipped during import |
| `dashlist` | ❌ Not Implemented | Skipped during import |
| `alertlist` | ❌ Not Implemented | Skipped during import |
| `news` | ⛔ Not Applicable | |
| `annolist` | ❌ Not Implemented | |
| `barchart` | ❌ Not Implemented | Skipped (distinct from `bargauge`) |
| `candlestick` | ❌ Not Implemented | |
| `canvas` | ⛔ Not Applicable | Interactive canvas not feasible in TUI |
| `datagrid` | ❌ Not Implemented | |
| `debug` | ⛔ Not Applicable | |
| `geomap` | ⛔ Not Applicable | Map visualization not feasible in TUI |
| `histogram` | ❌ Not Implemented | |
| `logs` | ❌ Not Implemented | |
| `nodeGraph` | ⛔ Not Applicable | |
| `piechart` | ❌ Not Implemented | |
| `state-timeline` | ❌ Not Implemented | |
| `status-history` | ❌ Not Implemented | |
| `trend` | ❌ Not Implemented | |
| `xychart` | ❌ Not Implemented | |

### Graph & Timeseries Parity

| Feature | JSON Field | Behavior | Grafana | grafana-tui |
|---|---|---|---|---|
| **Draw styles** | `fieldConfig.defaults.custom.drawStyle` | Line, points, and bars map to terminal graph styles | 🟡 | ✅ |
| **Point display** | `fieldConfig.defaults.custom.showPoints` | `always` overlays visible point markers; `never` suppresses area/line point markers | 🟡 | 🔶 |
| **Area fill** | `fieldConfig.defaults.custom.fillOpacity` | Nonzero fill opacity renders terminal/SVG area fill behind the line | 🟡 | 🔶 |
| **Stacking** | `fieldConfig.defaults.custom.stacking` | Parsed and retained; non-off modes render non-stacked in this slice | 🟡 | 🔶 |
| **Axis placement** | `fieldConfig.defaults.custom.axisPlacement` | `hidden` suppresses y-axis labels; left/right map to the terminal y-axis | 🟡 | 🔶 |
| **Axis grid** | `fieldConfig.defaults.custom.axisGridShow` | Controls per-panel autogrid guide lines | 🟡 | ✅ |
| **Threshold style** | `fieldConfig.defaults.custom.thresholdsStyle` | Dashed/line style is parsed for graph threshold rendering | 🟡 | 🔶 |

### Panel Common Fields

| JSON Field | Status | Notes |
|---|---|---|
| `title` | ✅ Supported | Displayed as the panel border title |
| `type` | ✅ Supported | Used to select the renderer |
| `gridPos` | ✅ Supported | 24-column grid layout fully supported |
| `gridPos.x` | ✅ Supported | |
| `gridPos.y` | ✅ Supported | |
| `gridPos.w` | ✅ Supported | |
| `gridPos.h` | ✅ Supported | |
| `id` | ❌ Not Implemented | Not used |
| `description` | ❌ Not Implemented | Not displayed |
| `timeFrom` / `timeShift` / `hideTimeOverride` | ❌ Not Implemented | Ignored without a diagnostic; panels use the dashboard range |
| `interval` | ✅ Supported | Panel min interval, including `>` prefixes and variables; invalid values emit a diagnostic. See [query resolution](/grafana-tui/configuration/#query-resolution) |
| `maxDataPoints` | ✅ Supported | Sets how many steps a range query divides the time range into; defaults to 1000 |
| `transparent` | ⛔ Not Applicable | TUI panels always have borders |
| `links` | ⛔ Not Applicable | No browser navigation |
| `repeat` | ✅ Supported | Panels and rows repeat once per selected variable value; copies saved by older Grafana versions (`repeatPanelId`) are dropped |
| `repeatDirection` | ✅ Supported | `h` (default) or `v` |
| `maxPerRow` | ✅ Supported | Horizontal copies per row; defaults to 4 |
| `collapsed` (row) | ✅ Supported | Initial collapsed state is preserved and interactive |
| `panels` (nested in row) | ✅ Supported | Nested panels and rows retain their hierarchy |

---

## Targets (Queries)

| JSON Field | Status | Notes |
|---|---|---|
| `targets` (array) | ✅ Supported | Multiple targets per panel supported |
| `targets[].expr` | ✅ Supported | PromQL expression |
| `targets[].legendFormat` | ✅ Supported | `{{label}}` placeholders are substituted, with or without spaces inside the braces, and labels a series lacks expand to nothing; `__auto` and empty formats use automatic series names |
| `targets[].refId` | ❌ Not Implemented | Not used |
| `targets[].datasource` | ❌ Not Implemented | Classic targets' `datasource` is not read, so any target with an `expr` (including Loki) is sent to the configured Prometheus without a diagnostic. V2 queries are filtered by datasource group |
| `targets[].interval` | ✅ Supported | Per-query min step; overrides the panel `interval` |
| `targets[].intervalFactor` | ❌ Not Implemented | |
| `targets[].instant` | ✅ Supported | Uses Prometheus instant `query` when true; Gauge, BarGauge, and Table default to instant |
| `targets[].format` | ❌ Not Implemented | Always treated as time_series |
| `targets[].hide` | ✅ Supported | Hidden targets are skipped during import |
| `targets[].exemplar` | ❌ Not Implemented | |
| `targets[].editorMode` | ⛔ Not Applicable | UI-only setting |

### PromQL Special Variables

| Variable | Status | Notes |
|---|---|---|
| `$__rate_interval` | ✅ Supported | `max($__interval + scrape interval, 4 × scrape interval)`, as in Grafana; the scrape interval is the query's min interval or `--scrape-interval` (default 15s) |
| `$__rate_interval_ms` | ✅ Supported | Millisecond form of `$__rate_interval` |
| `$__interval` | ✅ Supported | The query's step: the range divided by `maxDataPoints` (default 1000), rounded as Grafana does, no finer than the min interval or `--step`, and within Prometheus's 11,000-point limit |
| `$__interval_ms` | ✅ Supported | Millisecond form of `$__interval` |
| `$__range` | ✅ Supported | Current dashboard time range |
| `$__range_s` | ✅ Supported | Current dashboard time range in seconds |
| `$__range_ms` | ✅ Supported | Current dashboard time range in milliseconds |

---

## Templating (Variables)

| JSON Field | Status | Notes |
|---|---|---|
| `templating.list` | ✅ Supported | Variables extracted from dashboard |
| `templating.list[].name` | ✅ Supported | Used as `$var` or `${var}` in queries |
| `templating.list[].current.value` | ✅ Supported | Used as default value |
| `templating.list[].current.text` | 🔶 Partial | Used as fallback if `value` is missing |
| `templating.list[].allValue` | ✅ Supported | Used when value is `$__all`, falls back to `.*` |
| `templating.list[].type` | 🔶 Partial | `query` variables are resolved for Prometheus |
| `templating.list[].query` | 🔶 Partial | Supports Prometheus `label_values(...)`, limited to the time range, and `query_result(...)` |
| `templating.list[].definition` | 🔶 Partial | Used as a fallback query expression for dynamic query variables |
| `templating.list[].datasource` | ❌ Not Implemented | |
| `templating.list[].regex` | 🔶 Partial | Applied to dynamic query variable results |
| `templating.list[].sort` | ❌ Not Implemented | |
| `templating.list[].multi` | ✅ Supported | Several selected values are regex-escaped and joined as `(a\|b)`, as Grafana's Prometheus datasource does |
| `templating.list[].includeAll` | ✅ Supported | `All` selects every option; it interpolates as `allValue` when set, otherwise as all values joined |
| `templating.list[].refresh` | ✅ Supported | On load, on time range change (zoom, pan, return to live, `r`), or never; periodic refreshes do not re-query, and dependent variables follow the variables they reference. V2 `refresh` maps the same way |
| `templating.list[].options` | 🔶 Partial | Supply the values `All` selects and the default selection; there is no picker UI |
| `templating.list[].hide` | ❌ Not Implemented | |
| CLI `--var KEY=VALUE` override | ✅ Supported | Overrides dashboard defaults from command line; repeat `--var` for the same key to select several values |
| Config file `vars` override | ✅ Supported | Overrides via TOML config |

### Variable Substitution

| Pattern | Status | Notes |
|---|---|---|
| `$varname` | ✅ Supported | Simple substitution |
| `${varname}` | ✅ Supported | Braced substitution |
| `${varname:regex}` | ❌ Not Implemented | Format modifiers not supported |
| `${varname:pipe}` | ❌ Not Implemented | |
| `${varname:csv}` | ❌ Not Implemented | |
| `${varname:json}` | ❌ Not Implemented | |
| `${varname:queryparam}` | ❌ Not Implemented | |
| `$__all` | ✅ Supported | Replaced with `allValue` or `.*` |

---

## Field Configuration (`fieldConfig`)

`fieldConfig` is partially implemented. grafana-tui parses thresholds, explicit
min/max bounds, selected display format fields, threshold style, and per-panel
autogrid settings. Value mappings, display names, and field overrides remain
major gaps.

| JSON Field | Status | Notes |
|---|---|---|
| `fieldConfig` | 🔶 Partial | Parsed for supported defaults/custom fields below |
| `fieldConfig.defaults` | 🔶 Partial | Parsed for min/max, thresholds, and selected custom fields |
| `fieldConfig.defaults.unit` | 🔶 Partial | Common units are formatted as Grafana does: data (`bytes`/`bits` and `kbytes`–`gbytes` in IEC 1024 steps, their `dec*` forms in SI 1000 steps), data rate (`bps` bits/s and `Bps` bytes/s, which differ only by case, plus `binbps`/`binBps`), time (`ns` through `d`, scaled up or down to fit), `percent`, `percentunit`, `ops`, and request rate. Unknown units fall back to grafana-tui's compact SI formatter |
| `fieldConfig.defaults.min` | ✅ Supported | Used for Graph y-axis lower bounds, percentage thresholds, and Gauge limits |
| `fieldConfig.defaults.max` | ✅ Supported | Used for Graph y-axis upper bounds, gauge scaling, and threshold boundaries |
| `fieldConfig.defaults.decimals` | ✅ Supported | Controls numeric precision in panel values, graph axes, legends, and exports |
| `fieldConfig.defaults.color` | ❌ Not Implemented | Uses theme palette instead |
| `fieldConfig.defaults.mappings` | ❌ Not Implemented | Value mappings not supported; import diagnostics warn when mappings are ignored |
| `fieldConfig.defaults.noValue` | ✅ Supported | Shown for null values and in place of `No data` when a panel's queries return nothing, in the TUI and exports |
| `fieldConfig.defaults.displayName` | ❌ Not Implemented | |
| `fieldConfig.defaults.custom` | 🔶 Partial | Used for graph draw style, fill/points, axis placement, stacking metadata, threshold style, and axis grid visibility |
| `fieldConfig.defaults.custom.lineWidth` | ❌ Not Implemented | TUI limitation |
| `fieldConfig.defaults.custom.fillOpacity` | 🔶 Partial | Nonzero values enable terminal/SVG area fill; exact browser opacity is approximated |
| `fieldConfig.defaults.custom.pointSize` | ⛔ Not Applicable | TUI points use fixed terminal-cell markers |
| `fieldConfig.defaults.custom.axisLabel` | ❌ Not Implemented | |
| `fieldConfig.defaults.custom.axisGridShow` | ✅ Supported | Controls per-panel autogrid guide lines for graph/time-series panels |
| `fieldConfig.defaults.custom.thresholdsStyle` | 🔶 Partial | `mode` is parsed for threshold rendering; glyph style is also controlled by grafana-tui's marker setting |
| `fieldConfig.defaults.custom.scaleDistribution` | ❌ Not Implemented | Always linear |
| `fieldConfig.overrides` | ❌ Not Implemented | Ignored without a diagnostic |

### Thresholds

| JSON Field | Status | Notes |
|---|---|---|
| `fieldConfig.defaults.thresholds` | ✅ Supported | Applied to Graph limit lines and dynamic coloring for Stat, Gauge & BarGauge |
| `fieldConfig.defaults.thresholds.mode` | ✅ Supported | (`absolute` / `percentage`) |
| `fieldConfig.defaults.thresholds.steps` | ✅ Supported | |
| `fieldConfig.defaults.thresholds.steps[].value` | ✅ Supported | Evaluated mathematically against metric values |
| `fieldConfig.defaults.thresholds.steps[].color` | ✅ Supported | Maps keywords (e.g., `green`) and hex codes (e.g., `#FF0000`) |

---

## Panel Options (`options`)

Panel-specific `options` are not parsed yet. grafana-tui currently applies its own
compact TUI defaults for legends, stat sparklines, gauges, and inspect-mode
tooltips.

| JSON Field | Status | Notes |
|---|---|---|
| `options` | ❌ Not Implemented | Panel-specific options object is ignored |
| `options.legend` | ❌ Not Implemented | grafana-tui uses its own compact legend: up to a third of the panel, then `+N more`. Fullscreen (`f`) gives it a third of the screen |
| `options.legend.displayMode` | ❌ Not Implemented | Always shows inline legend |
| `options.legend.placement` | ❌ Not Implemented | Always bottom |
| `options.legend.calcs` | ❌ Not Implemented | No calculated legend values (min/max/avg) |
| `options.tooltip` | ❌ Not Implemented | Inspect mode serves as tooltip substitute |
| `options.tooltip.mode` | ❌ Not Implemented | |
| `options.orientation` | ❌ Not Implemented | |
| `options.reduceOptions` | ❌ Not Implemented | Stat/Gauge always use last value; import diagnostics warn only when reduce options ask for something else, so Grafana's default `lastNotNull` is not reported |
| `options.reduceOptions.calcs` | ❌ Not Implemented | |
| `options.reduceOptions.fields` | ❌ Not Implemented | |
| `options.textMode` | ❌ Not Implemented | |
| `options.colorMode` | ❌ Not Implemented | |
| `options.graphMode` | ❌ Not Implemented | Stat always shows sparkline |

---

## Annotations

| JSON Field | Status | Notes |
|---|---|---|
| `annotations` | ❌ Not Implemented | External file/command providers do not implement this Grafana field. |
| `annotations.list` | ❌ Not Implemented | External file/command providers do not implement this Grafana field. |

grafana-tui external file/command JSONL events are a separate, opt-in read-only source.
`panel_titles` is the grafana-tui field that sends external events to panels. It matches eligible
graph/timeseries panel titles exactly, not Grafana panel IDs. It does not imply
compatibility with Grafana annotation queries, APIs, `annotations`, or
`annotations.list`.

---

## Data Links & Transformations

| JSON Field | Status | Notes |
|---|---|---|
| `options.dataLinks` | ⛔ Not Applicable | No browser navigation in TUI |
| `transformations` | ❌ Not Implemented | V2 panels emit a diagnostic; Classic panels drop transformations without one |
| `transformations[].id` | ❌ Not Implemented | (e.g., `organize`, `merge`, `reduce`) |

---

## Alert Rules

| JSON Field | Status | Notes |
|---|---|---|
| `alert` | ❌ Not Implemented | Panel-level alerts |
| `alert.conditions` | ❌ Not Implemented | |
| `alert.notifications` | ❌ Not Implemented | |

---

## Datasource Configuration

| Feature | Status | Notes |
|---|---|---|
| Prometheus (`query_range`) | ✅ Supported | Primary and only supported datasource |
| Prometheus (`query` instant) | ✅ Supported | Used for dynamic template variables and instant panel targets |
| Prometheus labels API | ✅ Supported | Used for dynamic variable `label_values(...)` |
| Mixed datasource | ❌ Not Implemented | |
| InfluxDB | ❌ Not Implemented | |
| Loki | ❌ Not Implemented | |
| Elasticsearch | ❌ Not Implemented | |
| Other datasources | ❌ Not Implemented | |

---

## Summary Statistics

| Category | Supported | Partial | Not Implemented | Not Applicable |
|---|---|---|---|---|
| Dashboard Properties | 2 | 0 | 9 | 4 |
| Panel Types | 8 | 0 | 14 | 5 |
| Panel Common Fields | 14 | 0 | 3 | 2 |
| Targets / Queries | 6 | 0 | 5 | 1 |
| PromQL Variables | 7 | 0 | 0 | 0 |
| Templating | 9 | 6 | 3 | 0 |
| Variable Substitution | 3 | 0 | 5 | 0 |
| Field Config | 4 | 7 | 7 | 1 |
| Thresholds | 5 | 0 | 0 | 0 |
| Panel Options | 0 | 0 | 14 | 0 |
| Annotations | 0 | 0 | 2 | 0 |
| Data Links / Transforms | 0 | 0 | 2 | 1 |
| Alert Rules | 0 | 0 | 3 | 0 |
| Datasources | 3 | 0 | 5 | 0 |
| **Total** | **61** | **13** | **72** | **14** |

---

## Most Requested Missing Features

User feedback asks most often for these features, which grafana-tui does not have yet:

1. **Value mappings** (`fieldConfig.defaults.mappings`) — Map numeric values to text labels
2. **Broader unit format support** (`fieldConfig.defaults.unit`) — Extend the current common-unit subset to more Grafana unit families
3. **Reduce options** (`options.reduceOptions`) — Use min/max/mean/total instead of only the latest value
4. **Import diagnostics** — Warn clearly about skipped panel types and ignored high-impact fields
5. **Additional panel types** — `text`, `piechart`, `histogram`, `logs`

---

## What grafana-tui Does Instead

grafana-tui provides several TUI-native capabilities that don't map directly to Grafana JSON features:

| grafana-tui Feature | Description |
|---|---|
| **19 color themes** | Tokyo Night (night, storm, moon, day), Catppuccin (mocha, macchiato, frappe, latte), Gruvbox (dark and light, each hard, medium and soft), `dracula`, `monokai`, `solarized-dark`, `solarized-light`, `terminal` |
| **Keyboard navigation** | Vim-style (`j`/`k`), arrow keys, page up/down |
| **Panel search** | `/` opens a fuzzy-search popup |
| **Fullscreen mode** | `f` to focus on a single panel |
| **Inspect mode** | `v` enables cursor-based point-in-time inspection |
| **Y-axis toggle** | `y` switches between auto-scale and zero-based |
| **Series toggling** | `1`–`9` to show/hide individual series |
| **Autogrid toggle** | `g` toggles automatic guide lines |
| **Mouse support** | Click to select, scroll to navigate, drag cursor in fullscreen |
| **Smart caching** | Request deduplication and caching for identical queries |
| **Client-side downsampling** | Max-pooling to ~200 points to preserve peaks |
| **SVG/PNG export and recordings** | Save dashboard snapshots or changed-frame recording bundles |
| **TOML configuration** | Persistent config file for all CLI options |

---

*A review checked this document against the grafana-tui source code on `main` after v0.1.12. If you find an error, open an issue or PR.*
