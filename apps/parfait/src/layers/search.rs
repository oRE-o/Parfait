//! Search a snapshot of layer metadata. Browsing never changes the document.
use super::{Command, Icon, LayerId, Parfait};
use crate::{
    document_session::SessionKey,
    layer_controls::LAYER_COLORS,
    settings::search::{self, SearchInput},
    ui_text::{display_name, search_text},
    widgets,
    workspace::Palette,
};
use eframe::egui::{self, Color32, Id, Key, Rect, Sense, Ui, vec2};
use parfait_core::{Document, LayerContent, LayerKind};

#[cfg(test)]
mod tests;

type Color = [u8; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Raster,
    Folder,
    Text,
    Vector,
    Fill,
    Paper,
    Selection,
    QuickMask,
}

impl Kind {
    const ALL: [Self; 8] = [
        Self::Raster,
        Self::Folder,
        Self::Text,
        Self::Vector,
        Self::Fill,
        Self::Paper,
        Self::Selection,
        Self::QuickMask,
    ];
    fn of(doc: &Document, index: usize) -> Self {
        match doc.layers[index].kind {
            LayerKind::Folder => Self::Folder,
            LayerKind::Fill(_) => Self::Fill,
            LayerKind::Paper(_) => Self::Paper,
            LayerKind::Selection if doc.is_quick_mask_layer(index) => {
                Self::QuickMask
            }
            LayerKind::Selection => Self::Selection,
            LayerKind::Raster => {
                match doc.native_content(index).map(|n| n.body().as_ref()) {
                    Some(LayerContent::Text(_)) => Self::Text,
                    Some(LayerContent::Vector(_)) => Self::Vector,
                    None => Self::Raster,
                }
            }
        }
    }
    fn info(self) -> (&'static str, Icon, &'static str) {
        match self {
            Self::Raster => {
                ("래스터", Icon::Raster, "raster pixel 래스터 픽셀")
            }
            Self::Folder => ("폴더", Icon::Folder, "folder group 폴더 그룹"),
            Self::Text => ("텍스트", Icon::Text, "text type 텍스트 문자 글자"),
            Self::Vector => ("벡터", Icon::Vector, "vector path 벡터 경로"),
            Self::Fill => ("채우기", Icon::Fill, "fill solidcolor 채우기 단색"),
            Self::Paper => {
                ("용지", Icon::Rectangle, "paper background 용지 배경")
            }
            Self::Selection => {
                ("선택", Icon::SelectionPen, "selection 선택 선택범위")
            }
            Self::QuickMask => {
                ("퀵 마스크", Icon::LayerMask, "quickmask 퀵마스크")
            }
        }
    }
}

pub(super) fn row_kind(doc: &Document, index: usize) -> (&'static str, Icon) {
    let (name, icon, _) = Kind::of(doc, index).info();
    (name, icon)
}

pub(crate) fn layer_identity(
    doc: &Document,
    index: usize,
) -> (&'static str, Icon, String) {
    let (name, icon) = row_kind(doc, index);
    (name, icon, folder_path(doc, index).0)
}

fn folder_path(doc: &Document, index: usize) -> (String, bool) {
    let layer = &doc.layers[index];
    let mut visible = layer.visible;
    let mut parent = layer.parent;
    let mut path = Vec::new();
    while let Some(p) = parent.and_then(|id| doc.layer_index(id)) {
        let folder = &doc.layers[p];
        visible &= folder.visible;
        path.push(display_name(&folder.name));
        parent = folder.parent;
    }
    path.reverse();
    (path.join(" / "), visible)
}

struct Row {
    index: usize,
    id: LayerId,
    name: String,
    normalized: String,
    path: String,
    kind: Kind,
    // Visibility and lock include enclosing folders. Mask is per layer.
    flags: [bool; 7],
    color: Option<Color>,
}

impl Row {
    fn new(doc: &Document, index: usize) -> Self {
        let layer = &doc.layers[index];
        let (path, visible) = folder_path(doc, index);
        Self {
            index,
            id: layer.id,
            name: display_name(&layer.name),
            normalized: search_text(&layer.name),
            path,
            kind: Kind::of(doc, index),
            flags: [
                visible,
                !doc.layer_ancestors_unlocked(index),
                layer.mask.is_some(),
                layer.reference,
                layer.draft,
                layer.alpha_locked,
                layer.clipped,
            ],
            color: doc.layer_color(layer.id),
        }
    }

    fn draw(&self, ui: &mut Ui, selected: bool) -> egui::Response {
        let h = ui.text_style_height(&egui::TextStyle::Button).max(18.);
        let (r, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), h + 23.),
            Sense::click(),
        );
        let (label, icon, _) = self.kind.info();
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Button,
                true,
                selected,
                &self.name,
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(Id::new(("search_layer_row", self.index)), r)
        });
        if ui.is_rect_visible(r) {
            let visuals = ui.style().interact_selectable(&response, selected);
            let color = visuals.fg_stroke.color;
            let painter = ui.painter_at(r);
            if selected || response.hovered() || response.has_focus() {
                painter.rect_filled(r, 2., visuals.weak_bg_fill);
            }
            if let Some([red, g, b]) = self.color {
                painter.rect_filled(
                    Rect::from_min_size(r.min, vec2(5., r.height())),
                    0.,
                    Color32::from_rgb(red, g, b),
                );
            }
            let cell = |x| {
                Rect::from_center_size(
                    egui::pos2(x, r.center().y),
                    vec2(20., 20.),
                )
            };
            widgets::paint_flat_icon(
                ui,
                cell(r.left() + 20.),
                icon,
                selected,
                18.,
            );
            let [visible, locked, mask, ..] = self.flags;
            for (i, symbol) in [
                Some(if visible { Icon::Eye } else { Icon::EyeSlash }),
                locked.then_some(Icon::Lock),
                mask.then_some(Icon::LayerMask),
            ]
            .into_iter()
            .enumerate()
            {
                if let Some(symbol) = symbol {
                    widgets::paint_flat_icon(
                        ui,
                        cell(r.right() - 14. - i as f32 * 23.),
                        symbol,
                        selected,
                        16.,
                    );
                }
            }
            let text = painter.with_clip_rect(Rect::from_min_max(
                r.min + vec2(36., 0.),
                r.max - vec2(76., 0.),
            ));
            text.text(
                r.min + vec2(36., 1.),
                egui::Align2::LEFT_TOP,
                &self.name,
                egui::TextStyle::Button.resolve(ui.style()),
                color,
            );
            let path =
                if self.path.is_empty() { "최상위" } else { &self.path };
            text.text(
                r.min + vec2(36., h + 3.),
                egui::Align2::LEFT_TOP,
                format!("#{}  ·  {path}", self.index + 1),
                egui::FontId::proportional(12.),
                if selected { Color32::WHITE } else { Color32::from_gray(186) },
            );
            painter.hline(
                r.x_range(),
                r.bottom(),
                egui::Stroke::new(1., Color32::from_gray(48)),
            );
        }
        response.on_hover_ui(|ui| {
            ui.strong(&self.name);
            if !self.path.is_empty() {
                ui.label(&self.path);
            }
            ui.label(format!("{label}  ·  {}", color_name(self.color)));
            ui.label(
                self.flags
                    .iter()
                    .zip(PROPERTIES)
                    .map(|(&value, names)| names[1 + usize::from(!value)])
                    .collect::<Vec<_>>()
                    .join(" · "),
            );
        })
    }
}

const PROPERTIES: [[&str; 3]; 7] = [
    ["표시 전체", "표시", "숨김"],
    ["잠금 전체", "잠김", "잠금 해제"],
    ["마스크 전체", "마스크 있음", "마스크 없음"],
    ["참조 전체", "참조", "참조 제외"],
    ["밑그림 전체", "밑그림", "밑그림 제외"],
    ["투명 픽셀 전체", "투명 픽셀 잠김", "투명 픽셀 잠금 해제"],
    ["클리핑 전체", "클리핑", "클리핑 제외"],
];

fn color_name(color: Option<Color>) -> String {
    if let Some((name, _)) = LAYER_COLORS.iter().find(|(_, c)| *c == color) {
        format!("구분 색상 · {name}")
    } else {
        let [r, g, b] = color.unwrap_or_default();
        format!("#{r:02X}{g:02X}{b:02X}")
    }
}

#[derive(Default, PartialEq, Clone)]
struct Filters {
    text: String,
    kind: Option<Kind>,
    color: Option<Option<Color>>,
    properties: [usize; 7],
    folder_only: bool,
}

impl Filters {
    fn matches(&self, row: &Row, query: &str) -> bool {
        self.kind.is_none_or(|k| k == row.kind)
            && self.color.is_none_or(|c| c == row.color)
            && self
                .properties
                .iter()
                .zip(row.flags)
                .all(|(&p, flag)| p == 0 || (p == 1) == flag)
            && (row.normalized.contains(query)
                || row
                    .kind
                    .info()
                    .2
                    .split_whitespace()
                    .any(|alias| alias == query))
    }

    fn extra(&mut self, ui: &mut Ui, has_folder: bool) {
        let count = self.properties[3..].iter().filter(|&&n| n != 0).count()
            + usize::from(self.folder_only);
        let caption = if count == 0 {
            "추가 조건".to_owned()
        } else {
            format!("추가 조건 ({count})")
        };
        ui.menu_button(caption, |ui| {
            ui.add_enabled(
                has_folder,
                egui::Checkbox::new(
                    &mut self.folder_only,
                    "현재 폴더 안에서만",
                ),
            )
            .on_disabled_hover_text(
                "폴더나 그 안의 레이어를 선택한 뒤 검색하세요.",
            );
            ui.separator();
            for (current, names) in
                self.properties[3..].iter_mut().zip(&PROPERTIES[3..])
            {
                ui.label(names[0].trim_end_matches(" 전체"));
                ui.horizontal(|ui| {
                    for (n, name) in
                        ["전체", "포함", "제외"].into_iter().enumerate()
                    {
                        ui.selectable_value(current, n, name);
                    }
                });
            }
        });
    }

    fn controls(&mut self, ui: &mut Ui, colors: &[Color]) {
        ui.horizontal(|ui| {
            let width =
                (ui.available_width() - ui.spacing().item_spacing.x) / 2.;
            egui::ComboBox::from_id_salt("ls_kind")
                .width(width)
                .truncate()
                .selected_text(self.kind.map_or("종류 전체", |k| k.info().0))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.kind, None, "종류 전체");
                    for k in Kind::ALL {
                        ui.selectable_value(
                            &mut self.kind,
                            Some(k),
                            k.info().0,
                        );
                    }
                });
            egui::ComboBox::from_id_salt("ls_color")
                .width(width)
                .truncate()
                .selected_text(
                    self.color
                        .map_or_else(|| "구분 색상 전체".into(), color_name),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.color,
                        None,
                        "구분 색상 전체",
                    );
                    ui.selectable_value(&mut self.color, Some(None), "없음");
                    for &c in colors {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(
                                vec2(16., 16.),
                                Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                r,
                                2.,
                                Color32::from_rgb(c[0], c[1], c[2]),
                            );
                            ui.selectable_value(
                                &mut self.color,
                                Some(Some(c)),
                                color_name(Some(c)),
                            );
                        });
                    }
                });
        });
        ui.horizontal(|ui| {
            let width =
                (ui.available_width() - 2. * ui.spacing().item_spacing.x) / 3.;
            for (index, (current, names)) in
                self.properties.iter_mut().zip(PROPERTIES).take(3).enumerate()
            {
                let result = egui::ComboBox::from_id_salt(("ls_prop", index))
                    .width(width)
                    .truncate()
                    .selected_text(names[*current])
                    .show_ui(ui, |ui| {
                        for (n, name) in names.into_iter().enumerate() {
                            let choice = ui.selectable_value(current, n, name);
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    Id::new(("ls_choice", name)),
                                    choice.rect,
                                )
                            });
                            let _ = choice;
                        }
                    });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        Id::new(("ls_prop", index)),
                        result.response.rect,
                    )
                });
                result.response.on_hover_text(names[*current]);
            }
        });
    }
}

enum Action {
    Cancel,
    Select(u64),
}

pub(crate) struct LayerSearch {
    owner: SessionKey,
    rows: Vec<Row>,
    colors: Vec<Color>,
    folder: Option<u64>,
    filters: Filters,
    input: SearchInput,
    committed: String,
    selected: Option<LayerId>,
    last_click: Option<LayerId>,
    focus: bool,
    reveal: bool,
}

impl LayerSearch {
    fn new(owner: SessionKey, doc: &Document) -> Self {
        let rows: Vec<_> =
            (0..doc.layers.len()).rev().map(|i| Row::new(doc, i)).collect();
        let mut colors = Vec::new();
        for c in rows.iter().filter_map(|r| r.color) {
            if !colors.contains(&c) {
                colors.push(c);
            }
        }
        let active = &doc.layers[doc.active];
        let parent = if active.kind == LayerKind::Folder {
            Some(doc.active)
        } else {
            active.parent.and_then(|id| doc.layer_index(id))
        };
        let folder = parent.and_then(|i| {
            doc.layer_subtree_mask(i).map(|bits| bits & !(1 << i))
        });
        Self {
            owner,
            folder,
            rows,
            colors,
            filters: Filters::default(),
            committed: String::new(),
            input: SearchInput::default(),
            selected: Some(doc.layers[doc.active].id),
            last_click: None,
            focus: true,
            reveal: true,
        }
    }

    fn show(&mut self, ui: &mut Ui, height: f32) -> Option<Action> {
        let id = Id::new("layer_search_text");
        let before = self.filters.clone();
        let nav = self.input.read(ui, id, &mut self.filters.text, true);
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 100.).max(96.);
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.filters.text)
                    .id(id)
                    .desired_width(width)
                    .char_limit(128)
                    .hint_text("레이어 이름 또는 종류"),
            );
            if self.focus || nav.find {
                search::select_all(&field, &self.filters.text);
                self.focus = false;
            }
            if widgets::action_button(ui, "초기화", 76.).clicked() {
                self.filters = Filters::default();
                self.focus = true;
            }
        });
        self.filters.controls(ui, &self.colors);
        if !self.input.composing {
            self.committed = search_text(&self.filters.text);
        }
        let count_rect = ui
            .horizontal(|ui| {
                self.filters.extra(ui, self.folder.is_some());
                let count_rect = ui
                    .allocate_exact_size(
                        vec2(
                            76.,
                            ui.text_style_height(&egui::TextStyle::Button),
                        ),
                        Sense::hover(),
                    )
                    .0;
                ui.add(
                    egui::Label::new("↑ ↓ 이동 · Enter 선택 · 두 번 클릭")
                        .truncate(),
                );
                count_rect
            })
            .inner;
        let query = &self.committed;
        let results: Vec<_> = self
            .rows
            .iter()
            .filter(|row| {
                !self.filters.folder_only
                    || self
                        .folder
                        .is_some_and(|mask| mask & (1 << row.index) != 0)
            })
            .filter(|row| self.filters.matches(row, query))
            .collect();
        ui.painter().text(
            count_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("{} / {}", results.len(), self.rows.len()),
            egui::FontId::proportional(15.),
            ui.visuals().text_color(),
        );
        let changed = before != self.filters;
        if !egui::Popup::is_any_open(ui.ctx())
            && (before.kind != self.filters.kind
                || before.color != self.filters.color
                || before.properties != self.filters.properties
                || before.folder_only != self.filters.folder_only)
        {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let start = self
            .selected
            .and_then(|id| results.iter().position(|row| row.id == id))
            .unwrap_or(0);
        let cursor = start
            .saturating_add_signed(nav.direction)
            .min(results.len().saturating_sub(1));
        self.selected = results.get(cursor).map(|row| row.id);
        if changed || nav.direction != 0 {
            self.last_click = None;
        }
        let mut reveal = changed || self.reveal || nav.direction != 0;
        self.reveal = false;
        let mut accept = nav.enter;
        let mut all = false;
        let mut cancel = false;
        let mut clicked = None;
        egui::ScrollArea::vertical()
            .id_salt("search_results")
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                if results.is_empty() {
                    ui.label("일치하는 레이어가 없습니다.");
                }
                for row in &results {
                    let selected = self.selected == Some(row.id);
                    let r =
                        ui.push_id(row.id, |ui| row.draw(ui, selected)).inner;
                    if selected && reveal {
                        r.scroll_to_me_animation(
                            Some(egui::Align::Center),
                            egui::style::ScrollAnimation::none(),
                        );
                        reveal = false;
                    }
                    if r.clicked() {
                        clicked = Some(row.id);
                        // A click in another control just before a double-click can
                        // make egui report three releases. Require the same layer.
                        accept |= (self.last_click == Some(row.id)
                            && (r.double_clicked() || r.triple_clicked()))
                            || r.has_focus()
                                && ui.input(|i| i.key_pressed(Key::Enter));
                    }
                }
            });
        if let Some(id) = clicked {
            self.selected = Some(id);
            self.last_click = Some(id);
            ui.memory_mut(|m| m.request_focus(Id::new("layer_search_text")));
        }
        ui.separator();
        widgets::action_row(ui, |ui| {
            cancel = widgets::action_button(ui, "취소", 62.).clicked();
            accept |= ui
                .add_enabled_ui(!results.is_empty(), |ui| {
                    widgets::action_button(ui, "선택", 66.)
                })
                .inner
                .clicked();
            all = ui
                .add_enabled_ui(results.len() > 1, |ui| {
                    widgets::action_button(ui, "결과 모두 선택", 132.)
                })
                .inner
                .clicked();
        });
        if cancel {
            return Some(Action::Cancel);
        }
        if all {
            let mask =
                results.iter().fold(0u64, |mask, r| mask | (1 << r.index));
            return Some(Action::Select(mask));
        }
        if accept {
            let row = results.iter().find(|r| Some(r.id) == self.selected)?;
            return Some(Action::Select(1 << row.index));
        }
        None
    }
}

impl Parfait {
    pub(crate) fn open_layer_search(&mut self) {
        self.finish_layer_edit();
        let session = &self.documents.active_session;
        self.settings.layer_search =
            Some(LayerSearch::new(session.key, &session.document));
    }

    pub(crate) fn layer_search_ui(&mut self, ctx: &egui::Context) {
        let Some(mut search) = self.settings.layer_search.take() else {
            return;
        };
        if self.documents.active_key() != Some(search.owner) {
            return;
        }
        let mut open = true;
        let mut action = None;
        let popup = egui::Popup::is_any_open(ctx);
        let size = ctx.content_rect().size();
        let width = (size.x - 46.).clamp(300., 512.);
        let height = (size.y - 280.).clamp(88., 340.);
        egui::Window::new("레이어 검색")
            .id(Id::new("layer_search"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                ctx.content_rect().center()
                    - vec2(width * 0.5, height * 0.5 + 106.),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                action = search.show(ui, height);
            });
        if !open || (!popup && ctx.input(|i| i.key_pressed(Key::Escape))) {
            return;
        }
        let Some(action) = action else {
            self.settings.layer_search = Some(search);
            return;
        };
        let Action::Select(mask) = action else {
            return;
        };
        let Some(id) = search.selected else {
            return;
        };
        let doc = &self.documents.active_session.document;
        let Some(index) = doc.layer_index(id) else {
            return;
        };
        if doc.layers.len() != search.rows.len()
            || search
                .rows
                .iter()
                .any(|r| doc.layers.get(r.index).is_none_or(|l| l.id != r.id))
            || self.command_disabled_reason(Command::SearchLayers).is_some()
        {
            return;
        }
        self.select_layer_target(index, false);
        self.set_layer_selection(mask, index);
        let session = &mut self.documents.active_session;
        for row in &search.rows {
            if mask & (1 << row.index) != 0 {
                session.reveal_layer(row.index);
            }
        }
        session.layer_ui.list.scroll_to = Some(id);
        if !self.hide_panels
            && let Some(p) = self
                .workspace
                .panels
                .iter_mut()
                .find(|p| p.palette == Palette::Layers)
        {
            p.visible = true;
            p.collapsed = false;
        }
        ctx.request_repaint();
        ctx.request_repaint_of(Palette::Layers.viewport_id());
    }
}
