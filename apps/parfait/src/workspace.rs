//! Persistent dock rows, in-app floating palettes and independent native palette windows.
use crate::app::Parfait;
use eframe::egui::{self, Color32, Pos2, Rect};
use serde::{Deserialize, Serialize};
mod header;
#[cfg(any(target_os = "macos", test))]
mod native_drag;
mod opacity;
mod resize;
mod restore;
pub(crate) mod saved;

fn default_width_weight() -> f32 {
    1.
}

#[derive(Clone, Copy)]
struct OpacityTransition {
    from: f32,
    target: f32,
    started: f64,
    duration: f32,
}
impl OpacityTransition {
    fn value(self, now: f64) -> f32 {
        let t = ((now - self.started) as f32 / self.duration).clamp(0., 1.);
        if t >= 1. {
            self.target
        } else {
            self.from + (self.target - self.from) * (1. - (1. - t).powi(3))
        }
    }
}

fn detached_opacity(
    ui: &egui::Ui,
    bounds: Rect,
    inactive: f32,
    dragging: bool,
) -> f32 {
    let target = if dragging {
        0.5
    } else if ui.input(|i| {
        i.pointer.hover_pos().is_some_and(|pos| bounds.contains(pos))
    }) {
        1.
    } else {
        inactive
    };
    let now = ui.input(|i| i.time);
    let id =
        egui::Id::new(("palette_opacity", ui.ctx().viewport_id(), ui.id()));
    let value = ui.data_mut(|data| {
        let transition =
            data.get_temp_mut_or_insert_with(id, || OpacityTransition {
                from: target,
                target,
                started: now,
                duration: 0.12,
            });
        // Retarget from the displayed value so rapid enter/leave never jumps.
        let value = transition.value(now);
        if transition.target != target {
            *transition = OpacityTransition {
                from: value,
                target,
                started: now,
                duration: if target > value { 0.12 } else { 0.22 },
            };
        }
        value
    });
    if value != target {
        ui.ctx().request_repaint();
    }
    value
}

fn insertion_bar(from: Pos2, to: Pos2) -> Rect {
    if (from.x - to.x).abs() < 0.5 {
        Rect::from_min_max(from - egui::vec2(1.5, 0.), to + egui::vec2(1.5, 0.))
    } else {
        Rect::from_min_max(from - egui::vec2(0., 1.5), to + egui::vec2(0., 1.5))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Palette {
    Brushes,
    Properties,
    Sizes,
    Color,
    Navigator,
    Layers,
    History,
    Tools,
    Swatches,
    Sliders,
    QuickAccess,
    Alignment,
    WorkInfo,
    SubView,
    ToolSliders,
    LayerProperties,
}
impl Palette {
    pub const ALL: [Self; 16] = [
        Self::Brushes,
        Self::Properties,
        Self::Sizes,
        Self::Color,
        Self::Navigator,
        Self::Layers,
        Self::History,
        Self::Tools,
        Self::Swatches,
        Self::Sliders,
        Self::QuickAccess,
        Self::Alignment,
        Self::WorkInfo,
        Self::SubView,
        Self::ToolSliders,
        Self::LayerProperties,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Brushes => "보조 도구",
            Self::Properties => "도구 속성",
            Self::Sizes => "브러시 크기",
            Self::Color => "컬러 휠",
            Self::QuickAccess => "퀵 액세스",
            Self::Alignment => "정렬 / 분포",
            Self::WorkInfo => "작업 정보",
            Self::SubView => "서브 뷰",
            Self::LayerProperties => "레이어 속성",
            Self::ToolSliders => "도구 슬라이더",
            Self::Sliders => "컬러 슬라이더",
            Self::Swatches => "색상 견본",
            Self::Navigator => "내비게이터",
            Self::Layers => "레이어",
            Self::History => "작업 내역",
            Self::Tools => "도구",
        }
    }
    pub(super) fn minimum_width(self) -> f32 {
        if self == Self::Tools { 64. } else { 180. }
    }
    pub(crate) fn viewport_id(self) -> egui::ViewportId {
        egui::ViewportId::from_hash_of(("palette_window", self))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Location {
    Left,
    Right,
    Top,
    Floating,
    Window,
    Rail,
}
#[derive(Clone, Copy, Debug)]
enum DockDirection {
    Left,
    Right,
    Top,
    Bottom,
}
#[derive(Clone, Copy)]
enum DockTarget {
    Palette(Palette, DockDirection),
    Edge(Location),
}
#[cfg(any(target_os = "macos", test))]
#[derive(Clone)]
enum NativeAction {
    Placement(Placement),
    Dock(Palette, Option<DockTarget>, Pos2),
}
#[cfg(any(target_os = "macos", test))]
impl NativeAction {
    fn palette(&self) -> Palette {
        match self {
            Self::Placement(p) => p.palette,
            Self::Dock(p, ..) => *p,
        }
    }
}
#[cfg(any(target_os = "macos", test))]
#[derive(Clone)]
struct NativeChange {
    frame: u64,
    action: NativeAction,
}
impl DockDirection {
    fn at(rect: Rect, pos: Pos2) -> Self {
        let edge = (rect.width() * 0.12).clamp(10., 24.);
        if pos.y < rect.top() {
            Self::Top
        } else if pos.y > rect.bottom() {
            Self::Bottom
        } else if pos.x < rect.left() + edge {
            Self::Left
        } else if pos.x > rect.right() - edge {
            Self::Right
        } else if pos.y < rect.center().y {
            Self::Top
        } else {
            Self::Bottom
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Placement {
    pub palette: Palette,
    pub location: Location,
    pub visible: bool,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub row: Option<Palette>,
    #[serde(default)]
    pub column: Option<Palette>,
    #[serde(default)]
    pub window_rect: Option<[f32; 4]>,
    #[serde(skip)]
    restore: Option<restore::Pending>,
    #[serde(default = "default_width_weight")]
    pub inactive_opacity: f32,
    #[serde(skip)]
    scroll_offset: f32,
    pub height: f32,
    #[serde(default = "default_width_weight")]
    width_weight: f32,
    pub rect: [f32; 4],
}

fn parse_opacity_percent(text: &str) -> Option<f64> {
    text.trim()
        .strip_suffix('%')
        .unwrap_or(text)
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub panels: Vec<Placement>,
    pub left_width: f32,
    pub right_width: f32,
    #[serde(skip)]
    pub dragging: Option<Palette>,
    #[serde(skip)]
    pub resizing: bool,
    #[serde(skip)]
    slots: Vec<(Palette, Location, Rect)>,
    #[serde(skip)]
    drag_offset: egui::Vec2,
    #[serde(skip)]
    dock_bounds: Vec<(Location, Rect)>,
    #[serde(skip)]
    dock_clips: Vec<(Location, Rect)>,
    #[serde(skip)]
    drag_origin: Option<(usize, Placement)>,
    #[cfg(any(target_os = "macos", test))]
    #[serde(skip)]
    native_pointer: Option<(Palette, native_drag::Pointer)>,
    #[cfg(any(target_os = "macos", test))]
    #[serde(skip)]
    native_changes: Vec<NativeChange>,
    #[cfg(test)]
    #[serde(skip)]
    headers: Vec<(Palette, Rect)>,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            panels: Palette::ALL
                .into_iter()
                .enumerate()
                .map(|(i, p)| Placement {
                    palette: p,
                    location: if p == Palette::Tools {
                        Location::Rail
                    } else if i < 4 {
                        Location::Left
                    } else {
                        Location::Right
                    },
                    visible: !matches!(
                        p,
                        Palette::History
                            | Palette::Swatches
                            | Palette::Sliders
                            | Palette::QuickAccess
                            | Palette::Alignment
                            | Palette::WorkInfo
                            | Palette::SubView
                            | Palette::ToolSliders
                            | Palette::LayerProperties
                    ),
                    collapsed: p == Palette::Sizes,
                    row: None,
                    column: None,
                    window_rect: None,
                    restore: None,
                    inactive_opacity: 1.,
                    scroll_offset: 0.,
                    height: [
                        250., 265., 115., 190., 190., 400., 200., 300., 190.,
                        182., 236., 272., 224., 280., 136., 155.,
                    ][i],
                    width_weight: 1.,
                    rect: [
                        300. + i as f32 * 24.,
                        120. + i as f32 * 24.,
                        if p == Palette::Tools { 64. } else { 270. },
                        340.,
                    ],
                })
                .collect(),
            left_width: 260.,
            right_width: 250.,
            dragging: None,
            resizing: false,
            slots: Vec::new(),
            drag_offset: egui::Vec2::ZERO,
            dock_bounds: Vec::new(),
            dock_clips: Vec::new(),
            drag_origin: None,
            #[cfg(any(target_os = "macos", test))]
            native_pointer: None,
            #[cfg(any(target_os = "macos", test))]
            native_changes: Vec::new(),
            #[cfg(test)]
            headers: Vec::new(),
        }
    }
}
impl Workspace {
    pub(crate) fn upgrade_columns(&mut self) {
        for side in [Location::Left, Location::Right] {
            let rows = self.dock_rows(side);
            let mut keys = Vec::new();
            for row in rows {
                for (index, palette) in row.into_iter().enumerate() {
                    if keys.len() <= index {
                        keys.push(palette);
                    }
                    let placement = self
                        .panels
                        .iter_mut()
                        .find(|p| p.palette == palette)
                        .unwrap();
                    placement.column =
                        if index == 0 { None } else { Some(keys[index]) };
                    placement.row = None;
                }
            }
        }
    }
    pub(crate) fn upgrade_panels(&mut self, version: u32) {
        // Preserve the exact order and bounds of all older placements.
        for (since, panel) in [
            (63, Palette::Swatches),
            (64, Palette::Sliders),
            (74, Palette::QuickAccess),
            (75, Palette::Alignment),
            (76, Palette::WorkInfo),
            (77, Palette::SubView),
            (78, Palette::ToolSliders),
            (79, Palette::LayerProperties),
        ] {
            if version < since
                && !self.panels.iter().any(|p| p.palette == panel)
            {
                let placement = Self::default()
                    .panels
                    .into_iter()
                    .find(|p| p.palette == panel)
                    .unwrap();
                self.panels.push(placement);
            }
        }
    }
    pub(crate) fn upgrade_tools(&mut self) {
        if self.panels.len() == 7
            && !self.panels.iter().any(|p| p.palette == Palette::Tools)
        {
            self.panels.push(Self::default().panels.remove(7));
        }
    }
    pub(crate) fn upgrade_history(&mut self) {
        if self.panels.len() == 6
            && !self
                .panels
                .iter()
                .any(|placement| placement.palette == Palette::History)
        {
            self.panels.push(Self::default().panels.remove(6));
        }
    }
    pub(crate) fn same_preferences(&self, other: &Self) -> bool {
        self.left_width == other.left_width
            && self.right_width == other.right_width
            && self.panels.len() == other.panels.len()
            && self.panels.iter().zip(&other.panels).all(|(current, saved)| {
                current.palette == saved.palette
                    && current.location == saved.location
                    && current.visible == saved.visible
                    && current.collapsed == saved.collapsed
                    && current.row == saved.row
                    && current.column == saved.column
                    && current.window_rect == saved.window_rect
                    && current.inactive_opacity == saved.inactive_opacity
                    && current.height == saved.height
                    && current.width_weight == saved.width_weight
                    && current.rect == saved.rect
            })
    }
    pub fn validate(&self) -> bool {
        self.panels.len() == Palette::ALL.len()
            && Palette::ALL.iter().all(|p| {
                self.panels.iter().filter(|s| s.palette == *p).count() == 1
            })
            && [self.left_width, self.right_width]
                .iter()
                .all(|v| v.is_finite() && (180. ..=800.).contains(v))
            && self.panels.iter().all(|s| {
                s.window_rect.is_none_or(|r| {
                    r.iter().all(|v| v.is_finite())
                        && r[2] >= s.palette.minimum_width()
                        && r[3] >= 23.
                }) && s.inactive_opacity.is_finite()
                    && (0.2..=1.).contains(&s.inactive_opacity)
                    && s.height.is_finite()
                    && (60. ..=2000.).contains(&s.height)
                    && s.width_weight.is_finite()
                    && (0. ..=1000.).contains(&s.width_weight)
                    && s.rect.iter().all(|v| v.is_finite())
                    && s.rect[2] >= s.palette.minimum_width()
                    && s.rect[3] >= 80.
                    && (s.location != Location::Rail
                        || s.palette == Palette::Tools)
            })
    }
    pub fn relocate(
        &mut self,
        palette: Palette,
        location: Location,
        before: Option<Palette>,
        pos: Pos2,
    ) {
        let i = self.panels.iter().position(|s| s.palette == palette).unwrap();
        let mut item = self.panels.remove(i);
        self.reserve_row_identity(palette);
        item.location = location;
        item.column = before.and_then(|p| {
            self.panels.iter().find(|s| s.palette == p).and_then(|s| s.column)
        });
        item.row = before.and_then(|p| {
            self.panels
                .iter()
                .find(|s| s.palette == p)
                .map(|s| s.row.unwrap_or(s.palette))
        });
        if location == Location::Top {
            item.row = Some(Palette::Brushes);
        }
        if location == Location::Floating {
            item.rect[0] = pos.x;
            item.rect[1] = pos.y;
        }
        let index = before
            .and_then(|p| self.panels.iter().position(|s| s.palette == p))
            .unwrap_or(self.panels.len());
        self.panels.insert(index, item);
    }
    fn dock_rows(&self, side: Location) -> Vec<Vec<Palette>> {
        type RowKey = (Option<Palette>, Palette);
        let mut rows: Vec<(RowKey, Vec<Palette>)> = Vec::new();
        for p in self.panels.iter().filter(|p| p.visible && p.location == side)
        {
            let row = if side == Location::Top {
                Palette::Brushes
            } else {
                p.row.unwrap_or(p.palette)
            };
            let key =
                (if side == Location::Top { None } else { p.column }, row);
            if let Some((_, row)) = rows.iter_mut().find(|(id, _)| *id == key) {
                row.push(p.palette);
            } else {
                rows.push((key, vec![p.palette]));
            }
        }
        rows.into_iter().map(|(_, row)| row).collect()
    }
    fn dock_columns(&self, side: Location) -> Vec<Vec<Palette>> {
        let mut columns: Vec<(Option<Palette>, Vec<Palette>)> = Vec::new();
        for p in self.panels.iter().filter(|p| p.visible && p.location == side)
        {
            let key = if side == Location::Top { None } else { p.column };
            if let Some((_, column)) =
                columns.iter_mut().find(|(id, _)| *id == key)
            {
                column.push(p.palette);
            } else {
                columns.push((key, vec![p.palette]));
            }
        }
        columns.into_iter().map(|(_, column)| column).collect()
    }
    fn insert_line(
        &self,
        target: (Palette, Location, Rect),
        direction: DockDirection,
    ) -> Rect {
        let (palette, side, slot) = target;
        let row_key = |palette| {
            if side == Location::Top {
                Palette::Brushes
            } else {
                self.panels
                    .iter()
                    .find(|p| p.palette == palette)
                    .unwrap()
                    .row
                    .unwrap_or(palette)
            }
        };
        let key = row_key(palette);
        let column =
            self.panels.iter().find(|p| p.palette == palette).unwrap().column;
        let row = self
            .slots
            .iter()
            .filter(|(p, location, _)| {
                *location == side
                    && row_key(*p) == key
                    && self
                        .panels
                        .iter()
                        .find(|item| item.palette == *p)
                        .unwrap()
                        .column
                        == column
            })
            .map(|(_, _, r)| *r)
            .reduce(|a, b| a.union(b))
            .unwrap_or(slot);
        let column_bounds = self
            .slots
            .iter()
            .filter(|(p, location, _)| {
                *location == side
                    && self
                        .panels
                        .iter()
                        .find(|item| item.palette == *p)
                        .unwrap()
                        .column
                        == column
            })
            .map(|(_, _, rect)| *rect)
            .reduce(|a, b| a.union(b))
            .unwrap_or(slot);
        let (from, to) = match direction {
            DockDirection::Left => {
                (column_bounds.left_top(), column_bounds.left_bottom())
            }
            DockDirection::Right => {
                (column_bounds.right_top(), column_bounds.right_bottom())
            }
            DockDirection::Top => (row.left_top(), row.right_top()),
            DockDirection::Bottom => (row.left_bottom(), row.right_bottom()),
        };
        insertion_bar(from, to)
    }

    /// Rendered rows also supply the insertion-marker boundaries.
    fn dock_layout(
        &self,
        side: Location,
        bounds: Rect,
    ) -> Vec<(Palette, Rect)> {
        let columns = self.dock_columns(side);
        let rows = self.dock_rows(side);
        let minimums: Vec<f32> = columns
            .iter()
            .map(|column| {
                rows.iter()
                    .filter(|row| column.contains(&row[0]))
                    .map(|row| row.len())
                    .max()
                    .unwrap_or(1) as f32
                    * 180.
            })
            .collect();
        let minimum: f32 = minimums.iter().sum();
        let weights: Vec<f32> = columns
            .iter()
            .map(|column| {
                self.panels
                    .iter()
                    .find(|p| p.palette == column[0])
                    .unwrap()
                    .width_weight
            })
            .collect();
        let weight: f32 = weights.iter().sum();
        let mut x = bounds.left();
        let mut result = Vec::new();
        for (i, column) in columns.iter().enumerate() {
            let width = minimums[i]
                + (bounds.width() - minimum).max(0.)
                    * if weight > 0. {
                        weights[i] / weight
                    } else {
                        1. / columns.len() as f32
                    };
            let column_rows: Vec<_> = rows
                .iter()
                .filter(|row| column.contains(&row[0]))
                .cloned()
                .collect();
            result.extend(self.row_layout(
                Rect::from_min_size(
                    egui::pos2(x, bounds.top()),
                    egui::vec2(width, bounds.height()),
                ),
                column_rows,
            ));
            x += width;
        }
        result
    }
    fn row_layout(
        &self,
        bounds: Rect,
        rows: Vec<Vec<Palette>>,
    ) -> Vec<(Palette, Rect)> {
        let width = bounds
            .width()
            .max(rows.iter().map(|r| r.len()).max().unwrap_or(1) as f32 * 180.);
        let preferred: Vec<_> = rows
            .iter()
            .map(|row| {
                row.iter()
                    .filter_map(|palette| {
                        let p = self
                            .panels
                            .iter()
                            .find(|p| p.palette == *palette)
                            .unwrap();
                        (!p.collapsed).then_some(p.height + 29.)
                    })
                    .reduce(f32::max)
            })
            .collect();
        let fixed =
            preferred.iter().filter(|h| h.is_none()).count() as f32 * 23.;
        let expanded = preferred.iter().filter(|h| h.is_some()).count();
        let available = (bounds.height()
            - fixed
            - rows.len().saturating_sub(1) as f32 * 3.)
            .max(expanded as f32 * 89.);
        let mut heights: Vec<f32> =
            preferred.iter().map(|p| p.map_or(23., |_| 0.)).collect();
        let mut remaining = available;
        loop {
            let weight: f32 = preferred
                .iter()
                .enumerate()
                .filter(|(i, p)| p.is_some() && heights[*i] == 0.)
                .map(|(_, p)| p.unwrap())
                .sum();
            let mut clamped = false;
            for (i, p) in preferred.iter().enumerate() {
                if let Some(p) = p
                    && heights[i] == 0.
                    && remaining * p / weight.max(1.) < 89.
                {
                    heights[i] = 89.;
                    remaining -= 89.;
                    clamped = true;
                }
            }
            if !clamped {
                for (i, p) in preferred.iter().enumerate() {
                    if let Some(p) = p
                        && heights[i] == 0.
                    {
                        heights[i] = remaining * p / weight.max(1.);
                    }
                }
                break;
            }
        }
        let mut y = bounds.top();
        let mut result = Vec::new();
        for (row_index, row) in rows.into_iter().enumerate() {
            let row_height = heights[row_index];
            let weight_sum: f32 = row
                .iter()
                .map(|palette| {
                    self.panels
                        .iter()
                        .find(|placement| placement.palette == *palette)
                        .unwrap()
                        .width_weight
                })
                .sum();
            let extra = (width - row.len() as f32 * 180.).max(0.);
            let mut left = bounds.left();
            for palette in &row {
                let placement = self
                    .panels
                    .iter()
                    .find(|placement| placement.palette == *palette)
                    .unwrap();
                let cell_width = 180.
                    + extra
                        * if weight_sum > 0. {
                            placement.width_weight / weight_sum
                        } else {
                            1. / row.len() as f32
                        };
                let height = if placement.collapsed { 23. } else { row_height };
                result.push((
                    *palette,
                    Rect::from_min_size(
                        egui::pos2(left, y),
                        egui::vec2(cell_width, height),
                    ),
                ));
                left += cell_width;
            }
            y += row_height + 3.;
        }
        result
    }
    fn reserve_row_identity(&mut self, palette: Palette) {
        for side in [Location::Left, Location::Right] {
            if let Some(key) = self
                .panels
                .iter()
                .find(|p| {
                    p.palette != palette
                        && p.location == side
                        && p.column == Some(palette)
                })
                .map(|p| p.palette)
            {
                for p in &mut self.panels {
                    if p.location == side && p.column == Some(palette) {
                        p.column = Some(key);
                    }
                }
            }
            if let Some(key) = self
                .panels
                .iter()
                .find(|p| {
                    p.palette != palette
                        && p.location == side
                        && p.row == Some(palette)
                })
                .map(|p| p.palette)
            {
                for p in &mut self.panels {
                    if p.location == side && p.row == Some(palette) {
                        p.row = Some(key);
                    }
                }
            }
        }
    }
    fn dock_to(
        &mut self,
        palette: Palette,
        other: Palette,
        direction: DockDirection,
    ) {
        if palette == other {
            return;
        }
        let mut item = self.panels.remove(
            self.panels.iter().position(|p| p.palette == palette).unwrap(),
        );
        self.reserve_row_identity(palette);
        let target =
            self.panels.iter().find(|p| p.palette == other).unwrap().clone();
        let group = target.row.unwrap_or(other);
        item.location = target.location;
        item.column = target.column;
        if matches!(direction, DockDirection::Left | DockDirection::Right) {
            if target.location == Location::Top {
                item.row = Some(Palette::Brushes);
            } else {
                item.column = Some(palette);
                item.row = None;
            }
        } else {
            item.row = None;
        }
        let members: Vec<_> = self
            .panels
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.location == target.location
                    && p.column == target.column
                    && (matches!(
                        direction,
                        DockDirection::Left | DockDirection::Right
                    ) || p.row.unwrap_or(p.palette) == group)
            })
            .map(|(i, _)| i)
            .collect();
        let target_index =
            self.panels.iter().position(|p| p.palette == other).unwrap();
        let index = match direction {
            DockDirection::Left => {
                members.first().copied().unwrap_or(target_index)
            }
            DockDirection::Right => {
                members.last().copied().unwrap_or(target_index) + 1
            }
            DockDirection::Top => {
                members.first().copied().unwrap_or(target_index)
            }
            DockDirection::Bottom => {
                members.last().copied().unwrap_or(target_index) + 1
            }
        };
        self.panels.insert(index, item);
    }
    fn header(
        &mut self,
        ui: &mut egui::Ui,
        palette: Palette,
        placement_locked: bool,
    ) {
        let i = self.panels.iter().position(|p| p.palette == palette).unwrap();
        // Detached palettes still move freely, but cannot join a locked dock.
        let fixed = placement_locked
            && !matches!(
                self.panels[i].location,
                Location::Floating | Location::Window
            );
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 23.),
            egui::Sense::hover(),
        );
        let compact = palette == Palette::Tools && rect.width() < 90.;
        let drag_rect = if compact {
            rect
        } else {
            Rect::from_min_max(rect.min, rect.max - egui::vec2(42., 0.))
        };
        let response = ui.interact(
            drag_rect,
            ui.id().with("move"),
            if fixed {
                egui::Sense::click()
            } else {
                egui::Sense::click_and_drag()
            },
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                if fixed {
                    format!("{} 팔레트 · 배치 고정", palette.title())
                } else {
                    format!("{} 팔레트 이동", palette.title())
                },
            )
        });
        #[cfg(test)]
        self.headers.push((palette, drag_rect));
        header::paint(
            ui,
            rect,
            &response,
            palette,
            compact,
            self.panels[i].collapsed,
            fixed,
        );
        #[cfg(target_os = "macos")]
        let native_original = (self.panels[i].location == Location::Window
            && ui.ctx().viewport_id() != egui::ViewportId::ROOT)
            .then(|| self.panels[i].clone());
        if !compact {
            // Keyboard activation and a double click use only the draggable portion.
            // A single pen click must remain available to start a move.
            if response.double_clicked()
                || (response.clicked()
                    && !response.clicked_by(egui::PointerButton::Primary))
            {
                self.panels[i].collapsed = !self.panels[i].collapsed;
            }
            let collapse = Rect::from_min_size(
                rect.right_top() - egui::vec2(42., 0.),
                egui::vec2(21., 23.),
            );
            let close = Rect::from_min_size(
                rect.right_top() - egui::vec2(21., 0.),
                egui::vec2(21., 23.),
            );
            if ui
                .put(
                    collapse,
                    egui::Button::new(if self.panels[i].collapsed {
                        "+"
                    } else {
                        "−"
                    })
                    .frame(false),
                )
                .on_hover_text("팔레트 접기 / 펼치기")
                .clicked()
            {
                self.panels[i].collapsed = !self.panels[i].collapsed;
            }
            if ui
                .put(close, egui::Button::new("×").frame(false))
                .on_hover_text("팔레트 숨기기 · 창 메뉴에서 다시 열기")
                .clicked()
            {
                self.panels[i].visible = false;
            }
        }
        let menu = egui::Popup::context_menu(&response)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        menu.show(|ui| {
            if placement_locked {
                ui.weak(if compact {
                    "배치 고정"
                } else {
                    "팔레트 배치 고정 중"
                })
                .on_hover_text("창 → 팔레트 도크에서 고정을 해제하세요.");
                ui.separator();
            }
            if palette == Palette::Tools {
                if !placement_locked
                    && ui
                        .button(if compact {
                            "막대 도킹"
                        } else {
                            "왼쪽 도구 막대로 도킹"
                        })
                        .clicked()
                {
                    self.reserve_row_identity(palette);
                    self.panels[i].location = Location::Rail;
                    self.panels[i].row = None;
                    self.panels[i].column = None;
                    self.panels[i].collapsed = false;
                    ui.close();
                }
                if compact && ui.button("숨기기").clicked() {
                    self.panels[i].visible = false;
                    ui.close();
                }
            }
            let spawn = ui.add_enabled(
                !placement_locked,
                egui::Button::new(if compact {
                    "독립 창"
                } else {
                    "독립 창으로 열기"
                }),
            );
            #[cfg(test)]
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("native_command", palette)),
                    spawn.rect,
                )
            });
            if spawn.clicked() {
                self.panels[i].location = Location::Window;
                ui.close();
            }
            ui.separator();
            ui.label(if compact {
                "불투명도"
            } else {
                "마우스 밖 불투명도"
            });
            let track = (ui.ctx().content_rect().width() - 100.).clamp(0., 96.);
            self.panels[i].opacity_controls(ui, track);
            if ui.button(if compact { "100%" } else { "기본값 100%" }).clicked()
            {
                self.panels[i].inactive_opacity = 1.;
            }
            if placement_locked {
                return;
            }
            ui.separator();
            if ui
                .button(if compact { "위 도킹" } else { "위에 도킹" })
                .clicked()
            {
                self.reserve_row_identity(palette);
                self.panels[i].location = Location::Top;
                self.panels[i].column = None;
                self.panels[i].row = Some(Palette::Brushes);
                ui.close();
            }
            if ui
                .button(if compact {
                    "앱 안"
                } else {
                    "앱 안에 띄우기"
                })
                .clicked()
            {
                self.panels[i].location = Location::Floating;
                ui.close();
            }
            if ui
                .button(if compact {
                    "왼쪽 도킹"
                } else {
                    "왼쪽에 도킹"
                })
                .clicked()
            {
                self.reserve_row_identity(palette);
                self.panels[i].location = Location::Left;
                self.panels[i].row = None;
                self.panels[i].column = None;
                ui.close();
            }
            if ui
                .button(if compact {
                    "오른쪽 도킹"
                } else {
                    "오른쪽에 도킹"
                })
                .clicked()
            {
                self.reserve_row_identity(palette);
                self.panels[i].location = Location::Right;
                self.panels[i].row = None;
                self.panels[i].column = None;
                ui.close();
            }
        });
        if fixed {
            response.on_hover_text(if compact {
                "도구 막대 고정 · 창 → 팔레트 도크에서 해제"
            } else {
                "배치 고정 · 창 → 팔레트 도크에서 해제
더블클릭 또는 Enter로 접기 / 펼치기"
            });
            return;
        }
        let tool_drag = if palette == Palette::Tools {
            resize::track(
                ui,
                response.id,
                drag_rect,
                egui::CursorIcon::Grab,
                [rect.left(), rect.top(), rect.width(), rect.height()],
            )
            .filter(|drag| drag.delta.length() > 4.)
        } else {
            None
        };
        let drag_started = tool_drag.is_some()
            || (palette != Palette::Tools && response.drag_started());
        if drag_started && self.panels[i].location == Location::Window {
            #[cfg(not(target_os = "macos"))]
            if ui.input(|input| input.pointer.primary_down()) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
        } else if drag_started && self.dragging.is_none() {
            self.drag_origin = Some((i, self.panels[i].clone()));
            self.drag_offset = tool_drag
                .map(|drag| drag.origin)
                .or_else(|| ui.input(|input| input.pointer.press_origin()))
                .unwrap_or(rect.min)
                - rect.min;
            let item = &mut self.panels[i];
            if matches!(
                item.location,
                Location::Left | Location::Right | Location::Top
            ) && !item.collapsed
            {
                item.height = (ui.max_rect().height() - 29.).clamp(60., 2000.);
            }
            item.location = Location::Floating;
            item.rect[0] =
                rect.left() + tool_drag.map_or(0., |drag| drag.delta.x);
            item.rect[1] =
                rect.top() + tool_drag.map_or(0., |drag| drag.delta.y);
            item.rect[2] = rect.width().max(palette.minimum_width());
            self.dragging = Some(palette);
        }
        #[cfg(target_os = "macos")]
        let native_closing = native_original.is_some()
            && (self.panels[i].location != Location::Window
                || !self.panels[i].visible);
        #[cfg(target_os = "macos")]
        if native_closing {
            let action = NativeAction::Placement(self.panels[i].clone());
            self.panels[i] = native_original.unwrap();
            self.defer_native(ui.ctx(), action);
            native_drag::cancel(ui.ctx(), palette.viewport_id());
        }
        #[cfg(target_os = "macos")]
        if self.panels[i].location == Location::Window
            && ui.ctx().viewport_id() != egui::ViewportId::ROOT
            && !native_closing
        {
            if let Some(output) = native_drag::track(ui, drag_rect) {
                if self.native_pointer.is_none_or(|(p, _)| p == palette) {
                    self.native_pointer =
                        output.pointer.map(|point| (palette, point));
                }
                if let Some(rect) = output.requested {
                    let item = &mut self.panels[i];
                    let expanded =
                        item.window_rect.map_or(item.height + 29., |r| r[3]);
                    item.window_rect = Some([
                        rect.left(),
                        rect.top(),
                        rect.width(),
                        if item.collapsed { expanded } else { rect.height() },
                    ]);
                }
            } else {
                if self.native_pointer.is_some_and(|(p, _)| p == palette) {
                    self.native_pointer = None;
                }
                if drag_started && ui.input(|i| i.pointer.primary_down()) {
                    // Backends without a screen origin retain the OS move path.
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            }
        }
        let cursor = if response.dragged() {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        };
        response.on_hover_cursor(cursor).on_hover_text(if placement_locked {
            "드래그하여 이동 · 도킹은 창 → 팔레트 도크에서 고정을 해제하세요."
        } else if compact {
            "도구 · 드래그하여 이동 / 도킹 · 우클릭하여 배치 선택"
        } else {
            "드래그하여 이동 / 도킹 · 더블클릭 또는 Enter로 접기 / 펼치기
우클릭하여 배치 선택 · Esc로 이동 취소"
        });
    }
    /// Identical header, content and resize grip in both docked and floating hosts.
    fn shell(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut Parfait,
        palette: Palette,
    ) {
        ui.spacing_mut().item_spacing.y = 0.;
        if palette == Palette::Tools {
            ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
        }
        self.header(ui, palette, app.options.dock_locks.placement);
        let p =
            self.panels.iter().find(|p| p.palette == palette).unwrap().clone();
        if p.collapsed || !p.visible {
            return;
        }
        let body_height = if matches!(
            p.location,
            Location::Left | Location::Right | Location::Top | Location::Rail
        ) {
            (ui.max_rect().height() - 29.).max(60.)
        } else if p.location == Location::Window {
            p.window_rect
                .filter(|rect| rect[3] >= 89.)
                .map_or(p.height, |rect| (rect[3] - 29.).max(60.))
        } else {
            p.height
        };
        // Parfait temporarily lends the workspace to this renderer. Inspect
        // the real owner here instead of its empty placeholder in app callbacks.
        let editable = !self.has_drag() && !self.resizing;
        if palette == Palette::QuickAccess {
            ui.add_enabled_ui(editable, |ui| {
                app.quick_access_ui(ui, body_height, Some(self));
            });
        } else if matches!(
            palette,
            Palette::Brushes
                | Palette::Properties
                | Palette::Swatches
                | Palette::SubView
                | Palette::ToolSliders
        ) {
            ui.add_enabled_ui(editable, |ui| {
                app.palette(ui, palette, body_height)
            });
        } else {
            let body = egui::ScrollArea::vertical()
                .id_salt(("palette_body", palette))
                .vertical_scroll_offset(p.scroll_offset)
                .max_height(body_height)
                .min_scrolled_height(body_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.add_enabled_ui(editable, |ui| {
                        app.palette(ui, palette, body_height)
                    });
                });
            self.panels
                .iter_mut()
                .find(|p| p.palette == palette)
                .unwrap()
                .scroll_offset = body.state.offset.y;
        }
        if matches!(
            p.location,
            Location::Left | Location::Right | Location::Top | Location::Rail
        ) {
            return;
        }
        let (grip, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 6.),
            egui::Sense::hover(),
        );
        ui.painter().line_segment(
            [
                grip.center() - egui::vec2(18., 0.),
                grip.center() + egui::vec2(18., 0.),
            ],
            egui::Stroke::new(1., Color32::GRAY),
        );
    }
    fn dock_minimum(&self, side: Location, margin: f32) -> f32 {
        let rows = self.dock_rows(side);
        (self
            .dock_columns(side)
            .iter()
            .map(|column| {
                rows.iter()
                    .filter(|row| column.contains(&row[0]))
                    .map(|row| row.len())
                    .max()
                    .unwrap_or(1) as f32
                    * 180.
            })
            .sum::<f32>()
            + margin)
            .clamp(180., 800.)
    }
    fn dock_width(&self, side: Location, margin: f32) -> f32 {
        let minimum = self.dock_minimum(side, margin);
        let width = if side == Location::Left {
            self.left_width
        } else {
            self.right_width
        };
        width.clamp(minimum, 800.)
    }

    fn side(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut Parfait,
        location: Location,
    ) {
        if !self.panels.iter().any(|p| p.location == location && p.visible) {
            return;
        }
        let left = location == Location::Left;
        let panel = if location == Location::Top {
            egui::Panel::top("dock_top")
        } else if left {
            egui::Panel::left("dock_left")
        } else {
            egui::Panel::right("dock_right")
        };
        let dock_margin =
            egui::Frame::side_top_panel(ui.style()).total_margin().sum().x
                + ui.spacing().scroll.allocated_width()
                + 1.;
        let width = if location == Location::Top {
            self.panels
                .iter()
                .filter(|p| p.visible && p.location == location)
                .map(|p| p.height + 29.)
                .fold(140., f32::max)
                .min(ui.available_height() * 0.4)
        } else {
            self.dock_width(location, dock_margin)
        };
        let width = if location == Location::Top {
            width
        } else {
            let other = if left
                && self
                    .panels
                    .iter()
                    .any(|p| p.visible && p.location == Location::Right)
            {
                180.
            } else {
                0.
            };
            width.min((ui.available_width() - 320. - other).max(180.))
        };
        let result = panel.exact_size(width).resizable(false).show(ui, |ui| {
            let viewport = ui.available_rect_before_wrap();
            let dock_width =
                viewport.width() - ui.spacing().scroll.allocated_width();
            let stack = egui::ScrollArea::both()
                .id_salt(if left { "left_stack" } else { "right_stack" })
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let bounds = Rect::from_min_size(
                        ui.cursor().min,
                        egui::vec2(
                            ui.available_width().min(dock_width),
                            viewport.height(),
                        ),
                    );
                    let layout = self.dock_layout(location, bounds);
                    for (palette, rect) in &layout {
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .id_salt(*palette)
                                .max_rect(*rect),
                            |ui| {
                                ui.set_width(rect.width());
                                ui.set_clip_rect(
                                    ui.clip_rect().intersect(*rect),
                                );
                                self.shell(ui, app, *palette);
                            },
                        );
                        if self.dragging != Some(*palette) {
                            let visible = rect.intersect(viewport);
                            if visible.is_positive() {
                                self.slots.push((*palette, location, visible));
                            }
                        }
                    }
                    if location != Location::Top {
                        self.dock_resize(
                            ui,
                            location,
                            &layout,
                            app.options.dock_locks,
                        );
                    }
                    if let Some(total) =
                        layout.iter().map(|(_, r)| *r).reduce(|a, b| a.union(b))
                    {
                        ui.allocate_rect(total, egui::Sense::hover());
                    }
                });
            self.dock_bounds.push((
                location,
                Rect::from_min_size(
                    stack.inner_rect.min - stack.state.offset,
                    egui::vec2(
                        stack.inner_rect.width().min(dock_width),
                        stack.inner_rect.height(),
                    ),
                ),
            ));
            self.dock_clips.push((location, stack.inner_rect));
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new(("dock_scroll_geometry", left)),
                    (stack.inner_rect, stack.content_size),
                );
                data.insert_temp(
                    egui::Id::new(("dock_scroll_id", left)),
                    stack.id,
                )
            });
        });
        // Window constraints can temporarily narrow a locked column.
        // Keep the saved width so it returns when the window grows.
        if location == Location::Top || app.options.dock_locks.width {
            return;
        }
        let boundary = if left {
            result.response.rect.right()
        } else {
            result.response.rect.left()
        };
        let target = Rect::from_min_max(
            egui::pos2(
                boundary - if left { 10. } else { 0. },
                result.response.rect.top(),
            ),
            egui::pos2(
                boundary + if left { 0. } else { 10. },
                result.response.rect.bottom(),
            ),
        );
        let label = if left { "Resize left dock" } else { "Resize right dock" };
        let next_width = resize::handle(
            ui,
            egui::Id::new(label),
            target,
            egui::CursorIcon::ResizeHorizontal,
            label,
            [width, 0., 0., 0.],
        )
        .map(|drag| {
            self.resizing = true;
            (drag.initial[0] + drag.delta.x * if left { 1. } else { -1. })
                .clamp(self.dock_minimum(location, dock_margin), 800.)
        })
        .unwrap_or(width);
        if left {
            self.left_width = next_width;
        } else {
            self.right_width = next_width;
        }
    }
    fn native_is_dragging(&self, _palette: Palette) -> bool {
        #[cfg(any(target_os = "macos", test))]
        {
            self.native_pointer.is_some_and(|(p, _)| p == _palette)
        }
        #[cfg(not(any(target_os = "macos", test)))]
        false
    }
    pub(crate) fn has_drag(&self) -> bool {
        if self.dragging.is_some() {
            return true;
        }
        #[cfg(any(target_os = "macos", test))]
        {
            self.native_pointer.is_some()
        }
        #[cfg(not(any(target_os = "macos", test)))]
        false
    }
    fn commit_dock(
        &mut self,
        palette: Palette,
        target: Option<DockTarget>,
        pos: Pos2,
    ) {
        match target {
            Some(DockTarget::Palette(other, direction)) => {
                self.dock_to(palette, other, direction)
            }
            Some(DockTarget::Edge(side)) => {
                self.relocate(palette, side, None, pos)
            }
            None => {}
        }
    }
    fn dock_feedback(
        &self,
        ctx: &egui::Context,
        pos: Pos2,
        dock_area: Rect,
    ) -> Option<DockTarget> {
        let screen = ctx.content_rect();
        #[cfg(test)]
        ctx.data_mut(|data| {
            data.remove::<Rect>(egui::Id::new("dock_insert_line"))
        });
        if !pos.is_finite() || !screen.contains(pos) {
            return None;
        }
        let target = self
            .slots
            .iter()
            .copied()
            .find(|(_, _, r)| r.contains(pos))
            .or_else(|| {
                self.slots
                    .iter()
                    .copied()
                    .filter(|(_, _, r)| r.expand(6.).contains(pos))
                    .min_by(|(_, _, a), (_, _, b)| {
                        a.distance_sq_to_pos(pos)
                            .total_cmp(&b.distance_sq_to_pos(pos))
                    })
            });
        let edge = if pos.y < dock_area.top() + 45.
            && pos.x > dock_area.left() + 100.
            && pos.x < dock_area.right() - 100.
        {
            Some(Location::Top)
        } else if pos.x < screen.left() + 100. {
            Some(Location::Left)
        } else if pos.x > screen.right() - 100. {
            Some(Location::Right)
        } else {
            None
        };
        let direction = target.map(|(_, _, rect)| DockDirection::at(rect, pos));
        let marker = target
            .map(|target| self.insert_line(target, direction.unwrap()))
            .or_else(|| {
                edge.map(|side| match side {
                    Location::Top => insertion_bar(
                        dock_area.left_top(),
                        dock_area.right_top(),
                    ),
                    Location::Left => insertion_bar(
                        dock_area.left_top(),
                        dock_area.left_bottom(),
                    ),
                    _ => insertion_bar(
                        dock_area.right_top(),
                        dock_area.right_bottom(),
                    ),
                })
            });
        if let Some(marker) = marker {
            let marker = marker.intersect(screen);
            let paint = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::new("dock_feedback"),
            ));
            paint.rect_filled(
                marker.expand(1.5).intersect(screen),
                0.,
                Color32::from_black_alpha(180),
            );
            paint.rect_filled(marker, 0., Color32::from_rgb(230, 65, 75));
            #[cfg(test)]
            ctx.data_mut(|data| {
                data.insert_temp(egui::Id::new("dock_insert_line"), marker)
            });
        }
        target
            .map(|(other, _, _)| DockTarget::Palette(other, direction.unwrap()))
            .or_else(|| edge.map(DockTarget::Edge))
    }
    #[cfg(any(target_os = "macos", test))]
    fn defer_native(&mut self, ctx: &egui::Context, action: NativeAction) {
        let palette = action.palette();
        self.native_changes.retain(|c| c.action.palette() != palette);
        self.native_changes.push(NativeChange {
            frame: ctx.cumulative_frame_nr_for(egui::ViewportId::ROOT),
            action,
        });
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    #[cfg(any(target_os = "macos", test))]
    fn apply_native_changes(&mut self, ctx: &egui::Context) {
        let frame = ctx.cumulative_frame_nr_for(egui::ViewportId::ROOT);
        for change in std::mem::take(&mut self.native_changes) {
            if change.frame >= frame {
                self.native_changes.push(change);
                continue;
            }
            match change.action {
                NativeAction::Placement(item) => {
                    if let Some(current) = self
                        .panels
                        .iter_mut()
                        .find(|p| p.palette == item.palette)
                    {
                        *current = item;
                    }
                }
                NativeAction::Dock(palette, target, pos) => {
                    self.commit_dock(palette, target, pos)
                }
            }
            ctx.send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::Focus,
            );
        }
    }
    #[cfg(any(target_os = "macos", test))]
    fn finish_native_drag(
        &mut self,
        ctx: &egui::Context,
        dock_area: Rect,
        placement_locked: bool,
    ) {
        let Some((palette, pointer)) = self.native_pointer else {
            return;
        };
        if placement_locked {
            if pointer.released {
                self.native_pointer = None;
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            return;
        }
        let origin = ctx
            .input(|i| {
                i.raw
                    .viewports
                    .get(&egui::ViewportId::ROOT)
                    .filter(|v| v.minimized != Some(true))
                    .and_then(|v| v.inner_rect)
            })
            .filter(|r| r.is_finite() && r.is_positive())
            .map(|r| r.min);
        let pos = origin.map(|origin| pointer.point - origin.to_vec2());
        let target = pos.and_then(|p| self.dock_feedback(ctx, p, dock_area));
        if pointer.released {
            if let Some(pos) = pos
                && target.is_some()
            {
                self.defer_native(
                    ctx,
                    NativeAction::Dock(palette, target, pos),
                );
            }
            self.native_pointer = None;
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }
    pub fn draw(&mut self, ui: &mut egui::Ui, app: &mut Parfait) {
        #[cfg(any(target_os = "macos", test))]
        self.apply_native_changes(ui.ctx());
        self.resizing = false;
        self.slots.clear();
        self.dock_bounds.clear();
        self.dock_clips.clear();
        #[cfg(test)]
        self.headers.clear();
        let ctx = ui.ctx().clone();
        #[cfg(any(target_os = "macos", test))]
        if let Some((palette, _)) = self.native_pointer
            && (app.hide_panels
                || !self.panels.iter().any(|p| {
                    p.palette == palette
                        && p.visible
                        && p.location == Location::Window
                }))
        {
            native_drag::cancel(&ctx, palette.viewport_id());
            self.native_pointer = None;
        }
        if let Some(palette) = self.dragging {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape) || !i.focused) {
                if let Some((index, original)) = self.drag_origin.take() {
                    self.panels.retain(|p| p.palette != palette);
                    self.panels.insert(index.min(self.panels.len()), original);
                }
                self.dragging = None;
            } else if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                let p = self
                    .panels
                    .iter_mut()
                    .find(|p| p.palette == palette)
                    .unwrap();
                p.rect[0] = pos.x - self.drag_offset.x;
                p.rect[1] = pos.y - self.drag_offset.y;
            }
        }
        if !app.hide_panels
            && self.panels.iter().any(|p| {
                p.palette == Palette::Tools
                    && p.visible
                    && p.location == Location::Rail
            })
        {
            egui::Panel::left("tool_rail")
                .exact_size(34.)
                .resizable(false)
                .frame(
                    egui::Frame::NONE
                        .fill(crate::theme::tone(
                            ui,
                            47,
                            ui.visuals().extreme_bg_color,
                        ))
                        .inner_margin(2.),
                )
                .show(ui, |ui| self.shell(ui, app, Palette::Tools));
        }
        let dock_area = ui.available_rect_before_wrap();
        if !app.hide_panels {
            self.side(ui, app, Location::Top);
            self.side(ui, app, Location::Left);
            self.side(ui, app, Location::Right);
        }
        let floating: Vec<_> = self
            .panels
            .iter()
            .filter(|p| {
                !app.hide_panels
                    && p.visible
                    && p.location == Location::Floating
            })
            .cloned()
            .collect();
        let enabled = ui.is_enabled();
        for p in floating {
            let screen = ctx.content_rect();
            let pos = egui::pos2(
                p.rect[0].clamp(
                    screen.left(),
                    (screen.right() - p.rect[2]).max(screen.left()),
                ),
                p.rect[1].clamp(
                    screen.top(),
                    (screen.bottom() - 23.).max(screen.top()),
                ),
            );
            let response =
                egui::Area::new(egui::Id::new(("floating", p.palette)))
                    // An Area created directly on the context does not inherit
                    // the disabled workspace while a dialog is open.
                    .order(if enabled {
                        egui::Order::Foreground
                    } else {
                        egui::Order::Middle
                    })
                    .fixed_pos(pos)
                    .movable(false)
                    .interactable(enabled && self.dragging != Some(p.palette))
                    // Only the header is constrained above. Constraining the
                    // entire Area makes tall palettes jump while dragging.
                    .constrain(false)
                    .fade_in(false)
                    .default_size(egui::vec2(
                        p.rect[2],
                        if p.collapsed { 23. } else { p.height + 29. },
                    ))
                    .show(&ctx, |ui| {
                        let bounds = Rect::from_min_size(
                            pos,
                            egui::vec2(
                                p.rect[2],
                                if p.collapsed { 23. } else { p.height + 29. },
                            ),
                        );
                        let alpha = app.settings.preview_opacity(&p);
                        let opacity = detached_opacity(
                            ui,
                            bounds,
                            alpha,
                            self.dragging == Some(p.palette),
                        );
                        opacity::set_surface(ui, enabled, opacity);
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("floating_alpha", p.palette)),
                                opacity,
                            )
                        });
                        egui::Frame::NONE
                            .fill(crate::theme::tone(
                                ui,
                                57,
                                ui.visuals().panel_fill,
                            ))
                            .show(ui, |ui| {
                                ui.set_width(p.rect[2]);
                                self.shell(ui, app, p.palette);
                                self.floating_resize(
                                    ui,
                                    p.palette,
                                    Rect::from_min_size(
                                        ui.min_rect().min,
                                        egui::vec2(
                                            p.rect[2],
                                            if p.collapsed {
                                                23.
                                            } else {
                                                p.height + 29.
                                            },
                                        ),
                                    ),
                                );
                            });
                    });
            let item = self
                .panels
                .iter_mut()
                .find(|s| s.palette == p.palette)
                .unwrap();
            if !self.resizing {
                item.rect[0] = response.response.rect.left();
                item.rect[1] = response.response.rect.top();
            }
            item.rect[3] = (item.height + 29.).max(80.);
        }
        let windows: Vec<_> = self
            .panels
            .iter()
            .filter(|p| p.visible && p.location == Location::Window)
            .cloned()
            .collect();
        for p in windows {
            let visible = app.native_palettes_visible();
            let minimum = egui::vec2(
                p.palette.minimum_width(),
                if p.collapsed { 23. } else { 89. },
            );
            let maximum =
                egui::vec2(800., if p.collapsed { 23. } else { 2029. });
            let mut builder = egui::ViewportBuilder::default()
                .with_visible(visible)
                .with_title(format!("Parfait · {}", p.palette.title()))
                .with_transparent(true)
                .with_decorations(false)
                .with_inner_size([
                    p.rect[2],
                    if p.collapsed { 23. } else { p.height + 29. },
                ])
                .with_min_inner_size(minimum)
                .with_max_inner_size(maximum)
                .with_resizable(true);
            if let Some(r) = p.window_rect {
                builder =
                    builder.with_position([r[0], r[1]]).with_inner_size([
                        r[2],
                        if p.collapsed { 23. } else { r[3] },
                    ]);
            }
            ctx.show_viewport_immediate(
                p.palette.viewport_id(),
                builder,
                |ui, class| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        let item = self
                            .panels
                            .iter_mut()
                            .find(|s| s.palette == p.palette)
                            .unwrap();
                        #[cfg(target_os = "macos")]
                        {
                            let mut item = item.clone();
                            item.visible = false;
                            self.defer_native(
                                ui.ctx(),
                                NativeAction::Placement(item),
                            );
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            item.visible = false;
                        }
                        return;
                    }
                    if !visible {
                        return;
                    }
                    if class != egui::ViewportClass::EmbeddedWindow
                        && enabled
                        && self.dragging.is_none()
                        && !self.native_is_dragging(p.palette)
                        && !self.resizing
                    {
                        app.capture_palette_shortcuts(ui.ctx());
                    }
                    if class != egui::ViewportClass::EmbeddedWindow {
                        self.panels
                            .iter_mut()
                            .find(|s| s.palette == p.palette)
                            .unwrap()
                            .observe_native_rect(ui.ctx());
                    }
                    let opacity = detached_opacity(
                        ui,
                        ui.ctx().content_rect(),
                        app.settings.preview_opacity(&p),
                        self.native_is_dragging(p.palette),
                    );
                    opacity::set_surface(ui, enabled, opacity);
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE.fill(crate::theme::tone(
                            ui,
                            57,
                            ui.visuals().panel_fill,
                        )))
                        .show(ui, |ui| self.shell(ui, app, p.palette));
                    if class != egui::ViewportClass::EmbeddedWindow {
                        if p.palette == Palette::Brushes && !p.collapsed {
                            app.detached_brush_drop(
                                ui.ctx(),
                                enabled && !self.has_drag() && !self.resizing,
                            );
                        }
                        crate::chrome::resize_edges_with_limits(
                            ui, minimum, maximum,
                        );
                    }
                },
            );
        }
        if let Some(palette) = self.dragging {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                let target = if app.options.dock_locks.placement {
                    None
                } else {
                    self.dock_feedback(&ctx, pos, dock_area)
                };
                if ctx.input(|i| i.pointer.any_released()) {
                    self.commit_dock(palette, target, pos);
                    self.dragging = None;
                    self.drag_origin = None;
                }
            }
            if !ctx.input(|i| i.pointer.any_down()) {
                self.dragging = None;
                self.drag_origin = None;
            }
        }
        #[cfg(any(target_os = "macos", test))]
        self.finish_native_drag(
            &ctx,
            dock_area,
            app.options.dock_locks.placement,
        );
    }
}

impl Parfait {
    // Use the visible, clipped slot, including its header. Floating areas
    // can extend off-screen or overlap a dock, so also check the top layer.
    pub(crate) fn brush_drop_rect(&self, ctx: &egui::Context) -> Option<Rect> {
        if self.hide_panels || self.documents.is_empty() {
            return None;
        }
        let panel = self.workspace.panels.iter().find(|p| {
            p.palette == Palette::Brushes && p.visible && !p.collapsed
        })?;
        let rect = match panel.location {
            Location::Window => return None,
            Location::Floating => ctx.memory(|m| {
                m.area_rect(egui::Id::new(("floating", Palette::Brushes)))
            })?,
            _ => {
                self.workspace
                    .slots
                    .iter()
                    .find(|(id, side, _)| {
                        *id == Palette::Brushes && *side == panel.location
                    })?
                    .2
            }
        }
        .intersect(ctx.content_rect());
        rect.is_positive().then_some(rect)
    }

    pub(crate) fn over_brush_palette(
        &self,
        ctx: &egui::Context,
        pos: Pos2,
    ) -> bool {
        if !self.brush_drop_rect(ctx).is_some_and(|r| r.contains(pos)) {
            return false;
        }
        let area = egui::Id::new(("floating", Palette::Brushes));
        ctx.layer_id_at(pos).is_none_or(|layer| {
            layer.order < egui::Order::Foreground || layer.id == area
        })
    }
    pub fn workspace_ui(&mut self, ui: &mut egui::Ui) {
        self.update_previews(ui.ctx());
        // Publish ready canvas textures before any palette records its image.
        self.poll_composite(ui.ctx());
        self.navigator = Default::default();
        let mut workspace = std::mem::take(&mut self.workspace);
        workspace.draw(ui, self);
        self.workspace = workspace;
        if self.navigator.shown.is_none() {
            self.documents.active_session.view.navigator_drag = None;
        }
    }
}

#[cfg(test)]
mod command_guards;

#[cfg(test)]
mod tests {
    #[test]
    fn native_palette_drop_uses_root_screen_origin_and_shared_column_feedback()
    {
        let ctx = egui::Context::default();
        let mut workspace = Workspace::default();
        workspace
            .panels
            .iter_mut()
            .find(|p| p.palette == Palette::Color)
            .unwrap()
            .location = Location::Window;
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1000., 800.));
        let dock = Rect::from_min_max(egui::pos2(750., 40.), screen.max);
        workspace.slots = workspace
            .dock_layout(Location::Right, dock)
            .into_iter()
            .map(|(p, r)| (p, Location::Right, r))
            .collect();
        let origin = egui::pos2(-400., 160.);
        let pos = egui::pos2(752., 500.);
        let mut raw =
            egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().inner_rect =
            Some(Rect::from_min_size(origin, screen.size()));
        let mut output = ctx.run_ui(raw, |ui| {
            workspace.native_pointer = Some((
                Palette::Color,
                native_drag::Pointer {
                    point: origin + pos.to_vec2(),
                    released: false,
                },
            ));
            workspace.finish_native_drag(ui.ctx(), dock, false);
            let marker = ui
                .data(|d| d.get_temp::<Rect>(egui::Id::new("dock_insert_line")))
                .unwrap();
            assert_eq!(marker.min, egui::pos2(748.5, 40.));
            assert_eq!(marker.max, egui::pos2(751.5, 800.));
            assert_eq!(
                workspace
                    .panels
                    .iter()
                    .find(|p| p.palette == Palette::Color)
                    .unwrap()
                    .location,
                Location::Window
            );
            workspace.native_pointer.as_mut().unwrap().1.released = true;
            workspace.finish_native_drag(ui.ctx(), dock, false);
        });
        output.textures_delta.clear();
        assert_eq!(
            workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Color)
                .unwrap()
                .location,
            Location::Window
        );
        assert_eq!(workspace.native_changes.len(), 1);
        let mut output = ctx.run_ui(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ui| workspace.apply_native_changes(ui.ctx()),
        );
        output.textures_delta.clear();
        assert_eq!(
            workspace.dock_columns(Location::Right),
            vec![
                vec![Palette::Color],
                vec![Palette::Navigator, Palette::Layers]
            ]
        );
        assert!(workspace.native_pointer.is_none());
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Focus))
        );
        workspace
            .panels
            .iter_mut()
            .find(|p| p.palette == Palette::Color)
            .unwrap()
            .location = Location::Window;
        let mut output = ctx.run_ui(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ui| {
                workspace.native_pointer = Some((
                    Palette::Color,
                    native_drag::Pointer {
                        point: egui::pos2(-1000., 200.),
                        released: true,
                    },
                ));
                workspace.finish_native_drag(ui.ctx(), dock, false);
            },
        );
        output.textures_delta.clear();
        assert_eq!(
            workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Color)
                .unwrap()
                .location,
            Location::Window
        );
        assert!(workspace.native_pointer.is_none());
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn native_header_input_defers_child_lifecycle_until_a_later_root_frame() {
        fn child(
            ctx: &egui::Context,
            workspace: &mut Workspace,
            events: Vec<egui::Event>,
        ) {
            let viewport = Palette::Color.viewport_id();
            let mut raw = egui::RawInput {
                viewport_id: viewport,
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(270., 219.),
                )),
                events,
                focused: true,
                ..Default::default()
            };
            raw.viewports.insert(
                viewport,
                egui::ViewportInfo {
                    inner_rect: Some(Rect::from_min_size(
                        egui::pos2(100., 200.),
                        egui::vec2(270., 219.),
                    )),
                    parent: Some(egui::ViewportId::ROOT),
                    ..Default::default()
                },
            );
            let mut output = ctx
                .run_ui(raw, |ui| workspace.header(ui, Palette::Color, false));
            output.textures_delta.clear();
        }
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let mut workspace = Workspace::default();
        workspace
            .panels
            .iter_mut()
            .find(|p| p.palette == Palette::Color)
            .unwrap()
            .location = Location::Window;
        child(&ctx, &mut workspace, vec![]);
        let start = workspace
            .headers
            .iter()
            .find(|(p, _)| *p == Palette::Color)
            .unwrap()
            .1
            .center();
        let end = egui::pos2(252., 460.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        child(
            &ctx,
            &mut workspace,
            vec![
                button(start, true),
                egui::Event::PointerMoved(end),
                button(end, false),
            ],
        );
        assert_eq!(
            workspace.native_pointer.unwrap().1,
            native_drag::Pointer {
                point: egui::pos2(352., 660.),
                released: true
            }
        );
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1000., 800.));
        let dock = Rect::from_min_max(egui::pos2(750., 40.), screen.max);
        workspace.slots = workspace
            .dock_layout(Location::Right, dock)
            .into_iter()
            .map(|(p, r)| (p, Location::Right, r))
            .collect();
        let mut raw =
            egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().inner_rect =
            Some(Rect::from_min_size(egui::pos2(-400., 160.), screen.size()));
        let mut output = ctx.run_ui(raw, |ui| {
            workspace.finish_native_drag(ui.ctx(), dock, false);
            workspace.apply_native_changes(ui.ctx());
            assert_eq!(
                workspace
                    .panels
                    .iter()
                    .find(|p| p.palette == Palette::Color)
                    .unwrap()
                    .location,
                Location::Window
            );
        });
        output.textures_delta.clear();
        let mut output = ctx.run_ui(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ui| workspace.apply_native_changes(ui.ctx()),
        );
        output.textures_delta.clear();
        assert_eq!(
            workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Color)
                .unwrap()
                .location,
            Location::Right
        );
        assert!(workspace.native_changes.is_empty());
        // The close/hide path shares the same deferred lifecycle transaction.
        let mut item = workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Color)
            .unwrap()
            .clone();
        item.visible = false;
        let mut output = ctx.run_ui(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ui| {
                workspace.defer_native(
                    ui.ctx(),
                    NativeAction::Placement(item.clone()),
                );
                workspace.apply_native_changes(ui.ctx());
                assert!(
                    workspace
                        .panels
                        .iter()
                        .find(|p| p.palette == Palette::Color)
                        .unwrap()
                        .visible
                );
            },
        );
        output.textures_delta.clear();
        let mut output = ctx.run_ui(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ui| workspace.apply_native_changes(ui.ctx()),
        );
        output.textures_delta.clear();
        assert!(
            !workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Color)
                .unwrap()
                .visible
        );
    }
    #[test]
    fn palette_opacity_accepts_numbers_in_displayed_percent_units() {
        assert_eq!(parse_opacity_percent("35"), Some(35.));
        assert_eq!(parse_opacity_percent(" 35 % "), Some(35.));
        assert_eq!(parse_opacity_percent("100%"), Some(100.));
        assert_eq!(parse_opacity_percent("NaN"), None);
    }

    #[test]
    fn palette_opacity_transitions_continue_when_hover_reverses() {
        let ctx = egui::Context::default();
        let bounds =
            Rect::from_min_size(egui::pos2(50., 50.), egui::vec2(200., 200.));
        let frame = |time, hovered| {
            let mut opacity = 0.;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(800., 600.),
                    )),
                    time: Some(time),
                    events: vec![if hovered {
                        egui::Event::PointerMoved(bounds.center())
                    } else {
                        egui::Event::PointerGone
                    }],
                    ..Default::default()
                },
                |ui| opacity = detached_opacity(ui, bounds, 0.35, false),
            );
            output.textures_delta.clear();
            opacity
        };
        assert_eq!(frame(0., false), 0.35);
        assert_eq!(frame(1., true), 0.35);
        let rising = frame(1.06, true);
        assert!(rising > 0.35 && rising < 1.);
        // Reversing at the same time must preserve exactly what was displayed.
        assert_eq!(frame(1.06, false), rising);
        let falling = frame(1.17, false);
        assert!(falling > 0.35 && falling < rising);
        assert_eq!(frame(1.30, false), 0.35);
        assert_eq!(frame(2., true), 0.35);
        assert_eq!(frame(2.13, true), 1.);
        assert_eq!(frame(3., false), 1.);
        assert_eq!(frame(3.23, false), 0.35);
    }

    #[test]
    fn detached_surface_alpha_follows_mouse_instead_of_keyboard_focus() {
        for (focused, position, dragging, expected) in [
            (true, Some(egui::pos2(20., 20.)), false, 0.35),
            (false, Some(egui::pos2(100., 100.)), false, 1.),
            (true, Some(egui::pos2(100., 100.)), false, 1.),
            (true, None, false, 0.35),
            (true, Some(egui::pos2(100., 100.)), true, 0.5),
        ] {
            let ctx = egui::Context::default();
            let bounds = Rect::from_min_size(
                egui::pos2(50., 50.),
                egui::vec2(200., 200.),
            );
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(800., 600.),
                    )),
                    focused,
                    events: vec![position.map_or(
                        egui::Event::PointerGone,
                        egui::Event::PointerMoved,
                    )],
                    ..Default::default()
                },
                |ui| {
                    ui.multiply_opacity(detached_opacity(
                        ui, bounds, 0.35, dragging,
                    ));
                    egui::Frame::NONE.fill(Color32::from_gray(57)).show(
                        ui,
                        |ui| {
                            ui.set_min_size(egui::vec2(200., 200.));
                        },
                    );
                },
            );
            let alpha = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.fill != Color32::TRANSPARENT => {
                        Some(r.fill.a())
                    }
                    _ => None,
                })
                .expect("palette background is painted");
            output.textures_delta.clear();
            assert!(
                (f32::from(alpha) - expected * 255.).abs() <= 1.,
                "focus={focused} pos={position:?} alpha={alpha}"
            );
        }
    }

    #[test]
    fn insertion_markers_span_the_correct_row_boundary() {
        let mut workspace = Workspace::default();
        workspace.dock_to(
            Palette::Properties,
            Palette::Brushes,
            DockDirection::Right,
        );
        let a =
            Rect::from_min_size(egui::pos2(40., 100.), egui::vec2(180., 200.));
        let b = a.translate(egui::vec2(180., 0.));
        workspace.slots = vec![
            (Palette::Brushes, Location::Left, a),
            (Palette::Properties, Location::Left, b),
            (
                Palette::Color,
                Location::Left,
                Rect::from_min_size(a.left_bottom(), egui::vec2(180., 400.)),
            ),
        ];
        let target = workspace.slots[0];
        let vertical = workspace.insert_line(target, DockDirection::Right);
        assert_eq!(vertical.size(), egui::vec2(3., 600.));
        assert_eq!(vertical.center().x, a.right());
        let horizontal = workspace.insert_line(target, DockDirection::Bottom);
        assert_eq!(horizontal.size(), egui::vec2(180., 3.));
        assert_eq!(horizontal.center().y, a.bottom());
        assert!(matches!(
            DockDirection::at(a, egui::pos2(a.left() + 40., a.top() + 8.)),
            DockDirection::Top
        ));
    }

    #[test]
    fn side_docking_creates_full_height_columns_with_independent_stacks() {
        let mut workspace = Workspace::default();
        workspace.dock_to(
            Palette::Properties,
            Palette::Brushes,
            DockDirection::Right,
        );
        workspace.dock_to(
            Palette::Color,
            Palette::Properties,
            DockDirection::Bottom,
        );
        let bounds = Rect::from_min_size(Pos2::ZERO, egui::vec2(600., 800.));
        let layout = workspace.dock_layout(Location::Left, bounds);
        let get =
            |palette| layout.iter().find(|(p, _)| *p == palette).unwrap().1;
        let brushes = get(Palette::Brushes);
        let properties = get(Palette::Properties);
        let color = get(Palette::Color);
        assert_eq!(properties.top(), bounds.top());
        assert!((color.bottom() - bounds.bottom()).abs() < 0.1);
        assert_eq!(properties.x_range(), color.x_range());
        assert_eq!(brushes.right(), properties.left());
        workspace.dock_to(
            Palette::Properties,
            Palette::Brushes,
            DockDirection::Top,
        );
        assert!(
            workspace
                .dock_columns(Location::Left)
                .iter()
                .any(|c| c == &vec![Palette::Color])
        );
        let mut legacy = Workspace::default();
        legacy.panels[0].row = Some(Palette::Brushes);
        legacy.panels[1].row = Some(Palette::Brushes);
        let mut encoded = serde_json::to_value(&legacy).unwrap();
        for p in encoded["panels"].as_array_mut().unwrap() {
            p.as_object_mut().unwrap().remove("column");
        }
        let mut restored: Workspace = serde_json::from_value(encoded).unwrap();
        restored.upgrade_columns();
        assert!(restored.validate());
        assert_eq!(restored.dock_columns(Location::Left).len(), 2);
        assert_eq!(restored.panels[0].height, legacy.panels[0].height);
    }

    #[test]
    fn preference_comparison_covers_geometry_but_ignores_runtime_caches() {
        let original = super::Workspace::default();
        let mut runtime = original.clone();
        runtime.panels[0].scroll_offset = 40.;
        runtime.dragging = Some(super::Palette::Brushes);
        runtime.resizing = true;
        runtime.slots.push((
            super::Palette::Brushes,
            super::Location::Left,
            eframe::egui::Rect::EVERYTHING,
        ));
        runtime.drag_origin = Some((0, runtime.panels[0].clone()));
        assert!(original.same_preferences(&runtime));
        assert_eq!(
            serde_json::to_string(&original).unwrap(),
            serde_json::to_string(&runtime).unwrap()
        );
        let changes: [fn(&mut super::Workspace); 11] = [
            |workspace| workspace.right_width += 10.,
            |workspace| workspace.panels.swap(0, 1),
            |workspace| workspace.panels.pop().map(|_| ()).unwrap(),
            |workspace| workspace.panels[0].palette = super::Palette::Color,
            |workspace| workspace.panels[0].location = super::Location::Window,
            |workspace| workspace.panels[0].visible = false,
            |workspace| workspace.panels[0].row = Some(super::Palette::Color),
            |workspace| {
                workspace.panels[0].window_rect = Some([1., 2., 250., 300.])
            },
            |workspace| workspace.panels[0].height += 1.,
            |workspace| workspace.panels[0].width_weight += 0.5,
            |workspace| workspace.panels[0].rect[0] += 1.,
        ];
        for change in changes {
            let mut changed = original.clone();
            change(&mut changed);
            assert!(!original.same_preferences(&changed));
            assert_ne!(
                serde_json::to_string(&original).unwrap(),
                serde_json::to_string(&changed).unwrap()
            );
        }
    }

    use super::*;
    #[test]
    fn solid_dock_scrollbars_do_not_clip_single_column_palette_actions() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        for width in [196., 210., 260., 360.] {
            app.workspace.left_width = width;
            for frame_index in 0..30 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            egui::vec2(960., 640.),
                        )),
                        time: Some(width as f64 + frame_index as f64 / 30.),
                        ..Default::default()
                    },
                    |ui| app.workspace_ui(ui),
                );
                output.textures_delta.clear();
            }
            let (viewport, content) = ctx
                .data(|data| {
                    data.get_temp::<(Rect, egui::Vec2)>(egui::Id::new((
                        "dock_scroll_geometry",
                        true,
                    )))
                })
                .unwrap();
            assert!(
                content.x <= viewport.width() + 0.5,
                "width={width}: viewport={viewport:?}, content={content:?}"
            );
            let details = ctx
                .data(|data| {
                    data.get_temp::<Rect>(egui::Id::new((
                        "flat_icon",
                        "보조 도구 상세",
                    )))
                })
                .unwrap();
            assert!(details.right() <= viewport.right());
            assert_eq!(app.documents.active_session.document, artwork);
        }
    }

    #[test]
    fn batched_tool_rail_drag_keeps_release_position_without_changing_artwork()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let before = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(1280., 900.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.workspace_ui(ui),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let start = app
            .workspace
            .headers
            .iter()
            .find(|(p, _)| *p == Palette::Tools)
            .unwrap()
            .1
            .center();
        let end = egui::pos2(650., 330.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![
                egui::Event::PointerMoved(start),
                button(start, true),
                egui::Event::PointerMoved(end),
                button(end, false),
            ],
        );
        frame(&mut app, vec![]);
        let tools = app
            .workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Tools)
            .unwrap();
        assert_eq!(tools.location, Location::Floating);
        assert!(tools.rect[0] > 600. && tools.rect[0] < end.x);
        assert!(tools.rect[1] > 300. && tools.rect[1] < end.y);
        assert!(app.workspace.dragging.is_none());
        assert_eq!(app.documents.active_session.document, before);
    }

    #[test]
    fn header_context_menu_opens_a_separate_window() {
        for palette in [
            Palette::Brushes,
            Palette::Tools,
            Palette::Swatches,
            Palette::Sliders,
            Palette::QuickAccess,
            Palette::Alignment,
            Palette::WorkInfo,
            Palette::SubView,
            Palette::ToolSliders,
            Palette::LayerProperties,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let mut app =
                Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            app.workspace
                .panels
                .iter_mut()
                .find(|p| p.palette == palette)
                .unwrap()
                .visible = true;
            let frame = |app: &mut Parfait, events| {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            egui::vec2(1280., 900.),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| app.workspace_ui(ui),
                );
                out.textures_delta.clear();
            };
            frame(&mut app, vec![]);
            let p = app
                .workspace
                .headers
                .iter()
                .find(|(p, _)| *p == palette)
                .unwrap()
                .1
                .center();
            let button = |pos, pressed, button| egui::Event::PointerButton {
                pos,
                pressed,
                button,
                modifiers: Default::default(),
            };
            frame(
                &mut app,
                vec![
                    egui::Event::PointerMoved(p),
                    button(p, true, egui::PointerButton::Secondary),
                ],
            );
            frame(
                &mut app,
                vec![button(p, false, egui::PointerButton::Secondary)],
            );
            frame(&mut app, vec![]);
            let rect = ctx
                .data(|d| {
                    d.get_temp::<Rect>(egui::Id::new((
                        "native_command",
                        palette,
                    )))
                })
                .expect("right click should open native window menu");
            frame(
                &mut app,
                vec![
                    egui::Event::PointerMoved(rect.center()),
                    button(rect.center(), true, egui::PointerButton::Primary),
                ],
            );
            frame(
                &mut app,
                vec![button(
                    rect.center(),
                    false,
                    egui::PointerButton::Primary,
                )],
            );
            assert_eq!(
                app.workspace
                    .panels
                    .iter()
                    .find(|p| p.palette == palette)
                    .unwrap()
                    .location,
                Location::Window
            );
            assert!(app.workspace.dragging.is_none());
        }
    }
    #[test]
    fn side_docking_preview_matches_rendered_slot_and_window_state_roundtrips()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(1440., 1000.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.workspace_ui(ui),
            );
            out.textures_delta.clear();
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![]);
        let from = app
            .workspace
            .headers
            .iter()
            .find(|(p, _)| *p == Palette::Brushes)
            .unwrap()
            .1
            .center();
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(from), button(from, true)],
        );
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(from + egui::vec2(20., 0.))],
        );
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(egui::pos2(650., 300.))],
        );
        let target = app
            .workspace
            .slots
            .iter()
            .find(|(p, _, _)| *p == Palette::Properties)
            .unwrap()
            .2;
        let to = target.right_center() - egui::vec2(8., 0.);
        let bounds = app
            .workspace
            .dock_bounds
            .iter()
            .find(|(s, _)| *s == Location::Left)
            .unwrap()
            .1;
        let mut preview = app.workspace.clone();
        preview.dock_to(
            Palette::Brushes,
            Palette::Properties,
            DockDirection::Right,
        );
        let predicted = preview
            .dock_layout(Location::Left, bounds)
            .into_iter()
            .find(|(p, _)| *p == Palette::Brushes)
            .unwrap()
            .1;
        frame(&mut app, vec![egui::Event::PointerMoved(to)]);
        frame(&mut app, vec![button(to, false)]);
        frame(&mut app, vec![]);
        let actual = app
            .workspace
            .slots
            .iter()
            .find(|(p, _, _)| *p == Palette::Brushes)
            .unwrap()
            .2;
        assert!(
            (actual.min - predicted.min).length() < 3.,
            "{actual:?} != {predicted:?}"
        );
        assert!((actual.size() - predicted.size()).length() < 3.);
        let item = app
            .workspace
            .panels
            .iter_mut()
            .find(|p| p.palette == Palette::Brushes)
            .unwrap();
        item.location = Location::Window;
        item.window_rect = Some([100., 120., 260., 300.]);
        app.persist_preferences(true);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let item = restored
            .workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Brushes)
            .unwrap();
        assert_eq!(item.location, Location::Window);
        assert_eq!(item.window_rect, Some([100., 120., 260., 300.]));
    }
    #[test]
    fn moving_a_row_owner_does_not_merge_unrelated_rows() {
        let mut w = Workspace::default();
        w.dock_to(Palette::Properties, Palette::Brushes, DockDirection::Right);
        w.dock_to(Palette::Brushes, Palette::Color, DockDirection::Top);
        let rows = w.dock_rows(Location::Left);
        assert!(rows.iter().any(|r| r == &vec![Palette::Properties]));
        assert!(rows.iter().any(|r| r == &vec![Palette::Color]));
        assert!(rows.iter().any(|r| r == &vec![Palette::Brushes]));
    }
    #[test]
    fn escape_restores_original_dock_order_and_geometry() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let original = app.workspace.panels[0].clone();
        app.workspace.drag_origin = Some((0, original.clone()));
        app.workspace.dragging = Some(original.palette);
        app.workspace.relocate(
            original.palette,
            Location::Floating,
            None,
            egui::pos2(500., 200.),
        );
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1280., 900.),
                )),
                events: vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ui| app.workspace_ui(ui),
        );
        out.textures_delta.clear();
        assert!(app.workspace.dragging.is_none());
        assert_eq!(app.workspace.panels[0].palette, original.palette);
        assert_eq!(app.workspace.panels[0].location, original.location);
        assert_eq!(app.workspace.panels[0].rect, original.rect);
        assert_eq!(app.workspace.panels[0].height, original.height);
    }
    #[test]
    fn shared_header_collapses_hides_and_persists_without_losing_size() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(1280., 900.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.workspace_ui(ui),
            );
            out.textures_delta.clear();
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        for location in [Location::Left, Location::Floating] {
            {
                let p = &mut app.workspace.panels[0];
                p.location = location;
                p.visible = true;
                p.collapsed = false;
            }
            frame(&mut app, vec![]);
            frame(&mut app, vec![]);
            let r = app
                .workspace
                .headers
                .iter()
                .find(|(p, _)| *p == Palette::Brushes)
                .unwrap()
                .1;
            let pos = r.right_center() + egui::vec2(10.5, 0.);
            frame(
                &mut app,
                vec![egui::Event::PointerMoved(pos), button(pos, true)],
            );
            frame(&mut app, vec![button(pos, false)]);
            assert!(app.workspace.panels[0].collapsed);
            assert_eq!(
                app.workspace.panels[0].height,
                Workspace::default().panels[0].height
            );
            assert!(app.workspace.dragging.is_none());
            let pos = r.right_center() + egui::vec2(31.5, 0.);
            frame(
                &mut app,
                vec![egui::Event::PointerMoved(pos), button(pos, true)],
            );
            frame(&mut app, vec![button(pos, false)]);
            assert!(!app.workspace.panels[0].visible);
        }
        app.persist_preferences(true);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        assert!(restored.workspace.panels[0].collapsed);
        assert!(!restored.workspace.panels[0].visible);
        assert_eq!(
            restored.workspace.panels[0].height,
            Workspace::default().panels[0].height
        );
        // Existing preferences without collapse state still decode as expanded.
        let mut json = serde_json::to_value(&restored.workspace).unwrap();
        for panel in json["panels"].as_array_mut().unwrap() {
            panel.as_object_mut().unwrap().remove("collapsed");
        }
        let old: Workspace = serde_json::from_value(json).unwrap();
        assert!(old.validate());
        assert!(old.panels.iter().all(|p| !p.collapsed));
    }
    #[test]
    fn drag_detaches_and_preferences_restore_workspace_and_brushes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(1280., 900.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.workspace_ui(ui),
            );
            out.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        let r = app
            .workspace
            .slots
            .iter()
            .find(|s| s.0 == Palette::Brushes)
            .unwrap()
            .2;
        let start = r.min + egui::vec2(45., 11.);
        let end = egui::pos2(600., 300.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![egui::Event::PointerMoved(start)]);
        frame(&mut app, vec![button(start, true)]);
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(start + egui::vec2(15., 0.))],
        );
        frame(&mut app, vec![egui::Event::PointerMoved(end)]);
        let detached = app
            .workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Brushes)
            .unwrap();
        assert_eq!(detached.location, Location::Floating);
        // Preserve the actual docked size, including the header and grip.
        assert!((detached.height + 29. - r.height()).abs() < 1.);
        assert!((detached.rect[2] - r.width()).abs() < 2.);
        assert!(app.workspace.dragging.is_some());
        frame(&mut app, vec![button(end, false)]);
        assert_eq!(
            app.workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Brushes)
                .unwrap()
                .location,
            Location::Floating
        );
        frame(&mut app, vec![]);
        let from = app
            .workspace
            .headers
            .iter()
            .find(|v| v.0 == Palette::Brushes)
            .unwrap()
            .1
            .center();
        let to = app
            .workspace
            .headers
            .iter()
            .find(|v| v.0 == Palette::Navigator)
            .unwrap()
            .1
            .center();
        frame(&mut app, vec![egui::Event::PointerMoved(from)]);
        frame(&mut app, vec![button(from, true)]);
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(from + egui::vec2(15., 0.))],
        );
        frame(&mut app, vec![egui::Event::PointerMoved(to)]);
        frame(&mut app, vec![button(to, false)]);
        assert_eq!(
            app.workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Brushes)
                .unwrap()
                .location,
            Location::Right
        );
        frame(&mut app, vec![]);
        let grip = app
            .workspace
            .slots
            .iter()
            .find(|v| v.0 == Palette::Brushes)
            .unwrap()
            .2
            .center_bottom()
            - egui::vec2(0., 3.);
        let old_height = app
            .workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Brushes)
            .unwrap()
            .height;
        frame(&mut app, vec![egui::Event::PointerMoved(grip)]);
        frame(&mut app, vec![button(grip, true)]);
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(grip + egui::vec2(0., 35.))],
        );
        frame(&mut app, vec![button(grip + egui::vec2(0., 35.), false)]);
        let new_height = app
            .workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Brushes)
            .unwrap()
            .height;
        assert!(new_height > old_height);
        app.brush.pressure_curve = [0., 0.1, 0.3, 0.6, 1.].into();
        app.presets.push(crate::brushes::Preset {
            name: "My imported tip".into(),
            favorite: false,
            properties: Default::default(),
            brush: parfait_core::Brush {
                tip: parfait_core::BrushTip::Image {
                    width: 2,
                    height: 2,
                    mask: std::sync::Arc::new(vec![0, 128, 255, 64]),
                },
                ..Default::default()
            },
        });
        app.persist_preferences(true);
        assert!(app.error.is_none(), "{:?}", app.error);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        assert_eq!(
            restored
                .workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Brushes)
                .unwrap()
                .location,
            Location::Right
        );
        assert_eq!(
            restored
                .workspace
                .panels
                .iter()
                .find(|p| p.palette == Palette::Brushes)
                .unwrap()
                .height,
            new_height
        );
        assert_eq!(
            restored.brush.pressure_curve,
            parfait_core::ResponseCurve::from([0., 0.1, 0.3, 0.6, 1.])
        );
        assert_eq!(restored.presets.last().unwrap().name, "My imported tip");
        assert!(
            matches!(&restored.presets.last().unwrap().brush.tip,parfait_core::BrushTip::Image{mask,..} if mask.as_slice()==[0,128,255,64])
        );
    }
    #[test]
    fn docking_feedback_tracks_both_sides_and_scrolled_content() {
        for side in [Location::Left, Location::Right] {
            for scrolled in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let mut app =
                    Parfait::open_legacy(dir.path().to_owned()).unwrap();
                for p in &mut app.workspace.panels {
                    p.location = side;
                    p.height = 280.;
                }
                let ctx = egui::Context::default();
                crate::theme::apply(&ctx);
                let run = |app: &mut Parfait, events| {
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                Pos2::ZERO,
                                egui::vec2(1600., 1000.),
                            )),
                            events,
                            ..Default::default()
                        },
                        |ui| app.workspace_ui(ui),
                    );
                    out.textures_delta.clear();
                };
                run(&mut app, vec![]);
                run(&mut app, vec![]);
                let start = app
                    .workspace
                    .headers
                    .iter()
                    .find(|(p, _)| *p == Palette::Brushes)
                    .unwrap()
                    .1
                    .center();
                let button = |pos, pressed| egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Default::default(),
                };
                run(
                    &mut app,
                    vec![egui::Event::PointerMoved(start), button(start, true)],
                );
                run(
                    &mut app,
                    vec![egui::Event::PointerMoved(
                        start + egui::vec2(20., 0.),
                    )],
                );
                run(
                    &mut app,
                    vec![egui::Event::PointerMoved(egui::pos2(800., 300.))],
                );
                if scrolled {
                    // Read the actual stack ID from the rendered ScrollArea in side().
                    let actual_id = ctx
                        .data(|d| {
                            d.get_temp::<egui::Id>(egui::Id::new((
                                "dock_scroll_id",
                                side == Location::Left,
                            )))
                        })
                        .unwrap();
                    let mut state =
                        egui::scroll_area::State::load(&ctx, actual_id)
                            .unwrap();
                    state.offset.y = 140.;
                    state.store(&ctx, actual_id);
                    run(&mut app, vec![]);
                }
                let target = app
                    .workspace
                    .slots
                    .iter()
                    .find(|(p, _, _)| *p == Palette::Properties)
                    .unwrap()
                    .2;
                let to = target.right_center() - egui::vec2(4., 0.);
                run(&mut app, vec![egui::Event::PointerMoved(to)]);
                let target = app
                    .workspace
                    .slots
                    .iter()
                    .find(|(p, _, _)| *p == Palette::Properties)
                    .unwrap()
                    .2
                    .intersect(ctx.content_rect());
                let column_bounds = app
                    .workspace
                    .slots
                    .iter()
                    .filter(|(_, location, _)| *location == side)
                    .map(|(_, _, rect)| *rect)
                    .reduce(|a, b| a.union(b))
                    .unwrap()
                    .intersect(ctx.content_rect());
                let preview = ctx
                    .data(|d| {
                        d.get_temp::<Rect>(egui::Id::new("dock_insert_line"))
                    })
                    .unwrap();
                run(&mut app, vec![button(to, false)]);
                run(&mut app, vec![]);
                let actual = app
                    .workspace
                    .slots
                    .iter()
                    .find(|(p, _, _)| *p == Palette::Brushes)
                    .unwrap()
                    .2;
                assert!((preview.width() - 3.).abs() < 0.1);
                assert!((preview.center().x - target.right()).abs() < 0.1);
                assert!((preview.top() - column_bounds.top()).abs() < 0.1);
                assert!(
                    (preview.bottom() - column_bounds.bottom()).abs() < 0.1
                );
                assert!(actual.is_positive());
                let inserted = app
                    .workspace
                    .panels
                    .iter()
                    .find(|p| p.palette == Palette::Brushes)
                    .unwrap();
                let neighbor = app
                    .workspace
                    .panels
                    .iter()
                    .find(|p| p.palette == Palette::Properties)
                    .unwrap();
                assert_eq!(inserted.location, side);
                assert_ne!(inserted.column, neighbor.column);
                assert_eq!(inserted.row, None);
            }
        }
    }
    #[test]
    fn tall_floating_palette_keeps_grabbed_header_position() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        for p in &mut app.workspace.panels {
            p.visible = p.palette == Palette::Brushes;
            if p.visible {
                p.location = Location::Floating;
                p.height = 1200.;
                p.rect = [150., 200., 260., 1229.];
            }
        }
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let run = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.workspace_ui(ui),
            );
            out.textures_delta.clear();
        };
        run(&mut app, vec![]);
        run(&mut app, vec![]);
        let header = app.workspace.headers[0].1;
        assert!((header.top() - 200.).abs() < 2., "{header:?}");
        let from = header.min + egui::vec2(30., 11.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        run(
            &mut app,
            vec![egui::Event::PointerMoved(from), button(from, true)],
        );
        run(
            &mut app,
            vec![egui::Event::PointerMoved(from + egui::vec2(10., 0.))],
        );
        let to = egui::pos2(550., 400.);
        run(&mut app, vec![egui::Event::PointerMoved(to)]);
        let header = app.workspace.headers[0].1;
        assert!(
            (header.min - (to - egui::vec2(30., 11.))).length() < 2.,
            "{header:?}"
        );
        run(&mut app, vec![button(to, false)]);
        let item = app
            .workspace
            .panels
            .iter()
            .find(|p| p.palette == Palette::Brushes)
            .unwrap();
        assert_eq!(item.height, 1200.);
        assert_eq!(item.location, Location::Floating);
    }
}
