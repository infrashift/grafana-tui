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

mod annotations;
mod draw;
mod format;
mod layout;
mod legend;
mod panels;
mod tabs;
mod theme_picker;

pub(crate) use annotations::{annotation_cluster_page_size, render_annotation_modal};
pub(crate) use draw::draw_ui;
pub(crate) use format::{DisplayFormat, format_time, get_hash_color, value_to_heatmap_color};
#[cfg(test)]
pub(crate) use layout::test_support::visible_panel_rects;
pub(crate) use layout::{
    DashboardRect, DashboardRectKind, hit_test, scroll_selected_into_view, visible_dashboard_rects,
};
pub(crate) use legend::{LegendLayout, LegendMetrics, layout_legend};
pub(crate) use panels::{
    NoticeLevel, calculate_y_bounds, cluster_badge, data_notice, fit_panel_title, svg_time_ticks,
    svg_value_ticks,
};
pub(crate) use tabs::{render_tab_bar, tab_at, tab_bar_geometry, tab_title, truncate_title};
pub(crate) use theme_picker::{render_theme_picker, theme_picker_page_size};
