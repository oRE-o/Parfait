//! Transfer one layout without restoring another desktop's screen coordinates.
use super::*;
use crate::{
    file_dialog::GuardedDialog,
    settings_file::Format,
    widgets,
    workspace::{Palette, Placement},
};
use anyhow::{Result, ensure};
use std::path::{Path, PathBuf};

const FORMAT: Format = Format { extension: "playout", limit_kib: 32 };

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutFile {
    version: u32,
    name: String,
    widths: [f32; 2],
    panels: Vec<Panel>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Panel {
    palette: Palette,
    location: Location,
    visible: bool,
    collapsed: bool,
    row: Option<Palette>,
    column: Option<Palette>,
    inactive_opacity: f32,
    height: f32,
    width_weight: f32,
    rect: [f32; 4],
}

fn check(layout: &Workspace) -> Result<()> {
    ensure!(
        layout.validate()
            && layout.panels.iter().all(|p| {
                let [x, y, w, h] = p.rect;
                x.abs() <= 65536.
                    && y.abs() <= 65536.
                    && w <= 4096.
                    && h <= 4096.
            }),
        "팔레트 종류, 위치 또는 크기가 잘못되었습니다."
    );
    Ok(())
}

impl LayoutFile {
    fn save(path: PathBuf, name: &str, layout: &Workspace) -> Result<()> {
        check(layout)?;
        let name =
            Library::default().name(name, None).map_err(anyhow::Error::msg)?;
        let panels = layout
            .panels
            .iter()
            .map(|p| Panel {
                palette: p.palette,
                location: p.location,
                visible: p.visible,
                collapsed: p.collapsed,
                row: p.row,
                column: p.column,
                inactive_opacity: p.inactive_opacity,
                height: p.height,
                width_weight: p.width_weight,
                rect: p.rect,
            })
            .collect();
        FORMAT.save(
            path,
            &Self {
                version: 7,
                name,
                widths: [layout.left_width, layout.right_width],
                panels,
            },
        )
    }

    fn read(path: &Path, screen: egui::Rect) -> Result<Entry> {
        let file: Self = FORMAT.read(path)?;
        ensure!(
            matches!(file.version, 1..=7),
            "지원하지 않는 배치 파일 버전입니다 (v{}).",
            file.version
        );
        let name = Library::default()
            .name(&file.name, None)
            .map_err(anyhow::Error::msg)?;
        let mut layout = Workspace::default();
        [layout.left_width, layout.right_width] = file.widths;
        layout.panels = file
            .panels
            .into_iter()
            .map(|p| Placement {
                palette: p.palette,
                location: p.location,
                visible: p.visible,
                collapsed: p.collapsed,
                row: p.row,
                column: p.column,
                inactive_opacity: p.inactive_opacity,
                height: p.height,
                width_weight: p.width_weight,
                rect: p.rect,
                window_rect: None,
                restore: None,
                scroll_offset: 0.,
            })
            .collect();
        if file.version < 7 {
            let (count, since) = match file.version {
                1 => (10, 73),
                2 => (11, 74),
                3 => (12, 75),
                4 => (13, 76),
                5 => (14, 77),
                _ => (15, 78),
            };
            ensure!(
                layout.panels.len() == count,
                "이전 배치의 팔레트 수를 확인하세요."
            );
            layout.upgrade_panels(since);
        }
        check(&layout)?;
        for p in &mut layout.panels {
            if matches!(p.location, Location::Floating | Location::Window) {
                // Preserve detached palettes inside the application on first use.
                p.location = Location::Floating;
                p.rect[2] = p.rect[2]
                    .min(screen.width().max(p.palette.minimum_width()));
                p.height = p.height.min((screen.height() - 29.).max(60.));
                p.rect[0] = p.rect[0].clamp(
                    screen.left(),
                    (screen.right() - p.rect[2]).max(screen.left()),
                );
                p.rect[1] = p.rect[1].clamp(
                    screen.top(),
                    (screen.bottom() - p.height - 29.).max(screen.top()),
                );
            }
        }
        Ok(Entry { name, layout })
    }
}

#[derive(Default)]
pub(super) struct Exchange {
    incoming: Option<Entry>,
    selected_only: bool,
    source: Option<usize>,
    direct: bool,
    feedback: Option<Result<&'static str>>,
    reset_scroll: bool,
}
pub(super) enum Action {
    Keep,
    Back,
    Cancel,
    Add(Box<Entry>),
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Parfait 배치", &["playout"])
}

fn unique(library: &Library, name: &str) -> String {
    if library.name(name, None).is_ok() {
        return name.to_owned();
    }
    for n in 2..=LIMIT + 2 {
        let suffix = format!(" {n}");
        let prefix: String =
            name.chars().take(NAME_LIMIT - suffix.len()).collect();
        if let Ok(name) = library.name(&format!("{prefix}{suffix}"), None) {
            return name;
        }
    }
    unreachable!("more distinct names than library entries")
}

fn file_button(
    ui: &mut egui::Ui,
    label: &str,
    icon: widgets::Icon,
    width: f32,
) -> egui::Response {
    let response = widgets::action_button(ui, label, width);
    let slot = egui::Rect::from_center_size(
        response.rect.left_center() + egui::vec2(17., 0.),
        egui::Vec2::splat(22.),
    );
    widgets::paint_flat_icon(ui, slot, icon, false, 21.);
    response
}

impl Exchange {
    pub(super) fn direct() -> Self {
        Self { direct: true, ..Default::default() }
    }

    fn close(&self) -> Action {
        if self.direct { Action::Cancel } else { Action::Back }
    }

    pub(super) fn read(
        &mut self,
        path: &Path,
        library: &Library,
        screen: egui::Rect,
    ) {
        if library.0.len() >= LIMIT {
            return;
        }
        self.incoming = None;
        self.reset_scroll = true;
        self.feedback = match LayoutFile::read(path, screen) {
            Ok(mut entry) => {
                entry.name = unique(library, &entry.name);
                self.incoming = Some(entry);
                None
            }
            Err(e) => Some(Err(e)),
        };
    }

    fn controls(
        &mut self,
        ui: &mut egui::Ui,
        current: &Workspace,
        library: &Library,
        index: usize,
    ) {
        let source = self.source.get_or_insert(index);
        if let Some(entry) = library.0.get(*source) {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(!self.selected_only, "현재 화면")
                    .clicked()
                {
                    self.selected_only = false;
                }
                if ui
                    .selectable_label(self.selected_only, "선택한 내 배치")
                    .on_hover_text(&entry.name)
                    .clicked()
                {
                    self.selected_only = true;
                }
            });
        }
        if self.selected_only && library.0.len() > 1 {
            egui::ComboBox::from_id_salt("layout_export_source")
                .width(ui.available_width())
                .truncate()
                .show_index(ui, source, library.0.len(), |i| {
                    library.0[i].name.clone()
                });
        }
        let selected = library.0.get(*source);
        let (name, layout) = selected
            .filter(|_| self.selected_only)
            .map_or(("현재 화면", current), |entry| {
                (entry.name.as_str(), &entry.layout)
            });
        if selected.is_none() || (self.selected_only && library.0.len() == 1) {
            ui.add(
                egui::Label::new(egui::RichText::new(name).strong()).truncate(),
            )
            .on_hover_text(name);
        }
        layout.layout_preview(ui);
        let width = ui.available_width();
        if file_button(ui, "내보내기…", widgets::Icon::SaveAs, width)
            .on_hover_text("배치 내보내기 · Export workspace\n위 배치 하나를 새 .playout 파일로 저장합니다.")
            .clicked()
            && let Some(path) = picker()
                .set_title("배치 내보내기")
                .set_file_name("Parfait.playout")
                .guarded(ui.ctx())
                .save_file()
        {
            self.reset_scroll = true;
            self.feedback = Some(
                LayoutFile::save(path, name, layout)
                    .map(|_| "선택한 배치를 새 파일에 저장했습니다."),
            );
        }
        ui.separator();
        let full = library.0.len() >= LIMIT;
        let load = ui
            .add_enabled_ui(!full, |ui| {
                file_button(ui, "가져오기…", widgets::Icon::Import, width).on_hover_text("배치 가져오기 · Import workspace\n.playout 파일을 선택해 미리 봅니다.")
            })
            .inner;
        if load.clicked()
            && let Some(path) = picker()
                .set_title("배치 가져오기")
                .guarded(ui.ctx())
                .pick_file()
        {
            self.read(&path, library, ui.ctx().content_rect());
        }
        if full {
            ui.weak("내 배치가 16개입니다. 기존 배치를 정리한 뒤 가져오세요.");
        }
    }

    fn details(&self, ui: &mut egui::Ui) {
        if let Some(feedback) = &self.feedback {
            match feedback {
                Ok(text) => {
                    ui.label(*text);
                }
                Err(error) => {
                    ui.colored_label(
                        egui::Color32::LIGHT_RED,
                        error.to_string(),
                    );
                }
            }
        }
        if let Some(entry) = &self.incoming {
            ui.strong(format!("추가할 배치 · {}", entry.name));
            entry.layout.layout_preview(ui);
            ui.label("‘내 배치에 추가’ 후 관리 창에서 저장하거나 전환하세요.");
        } else {
            ui.weak(
                "이 창을 닫고 작업 화면에 .playout 파일을 놓아도 미리 볼 수 있습니다.",
            );
        }
        ui.weak("독립 창은 앱 안의 분리 팔레트로 엽니다. 모니터 좌표, 그림, 스킨과 단축키는 포함하지 않습니다.");
    }

    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        current: &Workspace,
        library: &Library,
        index: usize,
    ) -> Action {
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
        }) {
            return self.close();
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 42.).clamp(250., 490.);
        let height = (screen.height() - 90.).clamp(280., 480.);
        let initial = if library.0.is_empty() { 320. } else { 355. };
        let mut open = true;
        let mut add = false;
        let mut back = false;
        egui::Window::new("워크스페이스 파일")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                screen.center()
                    - egui::vec2(width, height.min(initial) + 42.) * 0.5,
            )
            .constrain_to(screen.shrink(6.))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 5.;
                let line =
                    ui.text_style_height(&egui::TextStyle::Button).max(24.);
                egui::ScrollArea::vertical()
                    .id_salt("layout_file_body")
                    .max_height(height - line - 32.)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        self.controls(ui, current, library, index);
                        self.details(ui);
                        if std::mem::take(&mut self.reset_scroll) {
                            ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                        }
                    });
                ui.separator();
                widgets::action_row(ui, |ui| {
                    let w = ((width - 6.) / 2.).min(180.);
                    back = widgets::action_button(
                        ui,
                        if self.direct { "닫기" } else { "돌아가기" },
                        w,
                    )
                    .clicked();
                    add = ui
                        .add_enabled_ui(
                            self.incoming.is_some() && library.0.len() < LIMIT,
                            |ui| {
                                widgets::primary_button(ui, "내 배치에 추가", w)
                                    .clicked()
                            },
                        )
                        .inner;
                });
            });
        if !open || back {
            return self.close();
        }
        if add && let Some(entry) = self.incoming.take() {
            return Action::Add(Box::new(entry));
        }
        Action::Keep
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::fs;

    #[test]
    fn layout_files_drop_desktop_coordinates_bound_imports_and_protect_original()
     {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("내 배치.playout");
        let mut source = Workspace::default();
        let panel = &mut source.panels[0];
        panel.location = Location::Window;
        panel.window_rect = Some([-7345., 4000., 240., 256.]);
        panel.inactive_opacity = 0.42;
        panel.rect = [9999., -64., 900., 1500.];
        panel.height = 1471.;
        source.dragging = Some(Palette::Layers);
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(410., 520.));
        LayoutFile::save(path.with_extension(""), "선화", &source).unwrap();
        let bytes = fs::read(&path).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(
            !text.contains("window_rect")
                && !text.contains("-7345")
                && !text.contains("dragging")
        );
        assert!(LayoutFile::save(path.clone(), "다른 이름", &source).is_err());
        assert!(
            LayoutFile::save(path.with_extension("png"), "선화", &source)
                .is_err()
        );
        assert!(fs::read(&path).unwrap() == bytes);
        let entry = LayoutFile::read(&path, screen).unwrap();
        let panel = &entry.layout.panels[0];
        assert_eq!(entry.name, "선화");
        assert_eq!(panel.location, Location::Floating);
        assert_eq!(panel.window_rect, None);
        assert_eq!(panel.inactive_opacity, 0.42);
        assert_eq!(&panel.rect[..3], &[0., 0., 410.]);
        assert_eq!(panel.height, 491.);
        assert!(entry.layout.validate());
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data["version"], 7);
        for (version, count) in
            [(1, 10), (2, 11), (3, 12), (4, 13), (5, 14), (6, 15)]
        {
            let mut old = data.clone();
            old["version"] = json!(version);
            old["panels"].as_array_mut().unwrap().truncate(count);
            fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
            let upgraded = LayoutFile::read(&path, screen).unwrap();
            assert!(upgraded.layout.same_preferences(&entry.layout));
            old["version"] = json!(7);
            fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
            assert!(LayoutFile::read(&path, screen).is_err());
        }
        for (field, bad) in [
            ("palette", json!("Layers")),
            ("inactive_opacity", json!(0.)),
            ("rect", json!([0, 0, 1e30, 300])),
            ("window_rect", json!(null)),
        ] {
            let mut file = data.clone();
            file["panels"][0][field] = bad;
            fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
            assert!(LayoutFile::read(&path, screen).is_err(), "{field}");
        }
        for (field, bad) in [
            ("version", json!(8)),
            ("version", json!(1)),
            ("name", json!("\n")),
            ("panels", json!([])),
            ("extra", json!(true)),
        ] {
            let mut file = data.clone();
            file[field] = bad;
            fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
            assert!(LayoutFile::read(&path, screen).is_err());
        }
        let mut large = bytes;
        large.resize(32 * 1024 + 1, b' ');
        fs::write(&path, large).unwrap();
        assert!(LayoutFile::read(&path, screen).is_err());
    }
}
