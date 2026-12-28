//! A picture can be artwork or a brush tip. Decide before queuing any file
//! and use the same routing for hover feedback and delivery.
use super::*;
use crate::{brushes::is_tip_file, widgets::Icon};
use egui::{Color32, Rect};

#[derive(Debug, PartialEq, Eq)]
enum Route {
    Tips,
    Art,
    Layout,
    Preset(PresetKind),
    Reject(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PresetKind {
    Preferences,
    Shortcuts,
    Skin,
    Swatches,
}

impl PresetKind {
    fn from_path(path: &Path) -> Option<Self> {
        if Parfait::swatch_file(path) {
            return Some(Self::Swatches);
        }
        let ext = path.extension()?;
        [
            ("pprefs", Self::Preferences),
            ("pkeys", Self::Shortcuts),
            ("pskin", Self::Skin),
        ]
        .into_iter()
        .find_map(|(suffix, kind)| {
            ext.eq_ignore_ascii_case(suffix).then_some(kind)
        })
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Preferences => ".pprefs · Preview preferences",
            Self::Shortcuts => ".pkeys · Preview shortcuts",
            Self::Swatches => "ACO · ACT · GPL · PAL · HEX · Preview swatches",
            Self::Skin => ".pskin · Preview interface colors",
        }
    }
}

#[derive(Default)]
struct Contents {
    count: usize,
    images: usize,
    has_psd: bool,
    has_painting: bool,
    tips: usize,
    layout: bool,
    preset: Option<PresetKind>,
    sut: usize,
    kpp: usize,
}

impl Contents {
    fn inspect<'a>(files: impl Iterator<Item = Option<&'a Path>>) -> Self {
        let mut c = Self::default();
        for path in files {
            c.count += 1;
            let Some(path) = path else { continue };
            if is_tip_file(path) {
                c.tips += 1;
                if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("sut"))
                {
                    c.sut += 1;
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("kpp"))
                {
                    c.kpp += 1;
                }
            } else if let Some(kind) = PresetKind::from_path(path) {
                c.preset = Some(kind);
            } else if is_layout(path) {
                c.layout = true;
            } else if crate::brushes::is_tip_image(path) {
                c.images += 1;
                c.has_painting |=
                    crate::image_import::Painting::from_path(path).is_some();
                c.has_psd |= path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("psd"));
            }
        }
        c
    }

    fn route(&self, palette: bool) -> Route {
        if let Some(kind) = self.preset {
            return if self.count == 1 {
                Route::Preset(kind)
            } else if kind == PresetKind::Swatches {
                Route::Reject("색상표 파일 하나만 따로 놓아 주세요.")
            } else {
                Route::Reject("설정 파일 하나만 따로 놓아 주세요.")
            };
        }
        if palette && self.images + self.tips == self.count
            || self.tips == self.count
        {
            if self.count > 64 {
                return Route::Reject(
                    "브러시 파일은 한 번에 64개까지 놓아 주세요.",
                );
            }
            if self.sut == self.count {
                return Route::Reject(
                    "SUT 직접 읽기는 지원하지 않습니다. 브러시 끝 이미지 또는 ABR을 사용하세요.",
                );
            }
            if self.kpp == self.count {
                return Route::Reject(
                    "KPP 설정은 지원하지 않습니다. Krita BUNDLE의 팁 또는 PNG를 사용하세요.",
                );
            }
            if self.sut + self.kpp == self.count {
                return Route::Reject(
                    "KPP·SUT 설정은 지원하지 않습니다. PNG 팁이나 원본 BUNDLE·ABR을 사용하세요.",
                );
            }
            return Route::Tips;
        }
        if self.tips > 0 {
            if self.tips + self.images == self.count {
                return Route::Reject(
                    "이미지와 브러시를 함께 가져오려면 보조 도구 팔레트에 놓아 주세요.",
                );
            }
            return Route::Reject(
                "브러시와 문서·배치 파일을 따로 놓아 주세요.",
            );
        }
        if self.layout { Route::Layout } else { Route::Art }
    }
}

// winit delivers native file paths without coordinates, and regular pointer
// events can stop during an OS drag. Query only while handling a file drag.
// macOS uses global logical points, Windows uses physical desktop pixels.
#[cfg(all(target_os = "macos", not(test)))]
fn desktop_pointer(ctx: &egui::Context) -> Option<egui::Pos2> {
    use core_graphics::{
        event::CGEvent,
        event_source::{CGEventSource, CGEventSourceStateID},
    };
    let source =
        CGEventSource::new(CGEventSourceStateID::CombinedSessionState).ok()?;
    let p = CGEvent::new(source).ok()?.location();
    Some(egui::pos2(p.x as f32, p.y as f32) / ctx.zoom_factor())
}
#[cfg(all(target_os = "windows", not(test)))]
fn desktop_pointer(ctx: &egui::Context) -> Option<egui::Pos2> {
    use windows_sys::Win32::{
        Foundation::POINT, UI::WindowsAndMessaging::GetCursorPos,
    };
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: GetCursorPos writes a single POINT to the live stack value.
    (unsafe { GetCursorPos(&mut p) } != 0)
        .then(|| egui::pos2(p.x as f32, p.y as f32) / ctx.pixels_per_point())
}
fn pointer(ctx: &egui::Context) -> Option<egui::Pos2> {
    #[cfg(all(any(target_os = "macos", target_os = "windows"), not(test)))]
    if let Some(rect) = ctx.input(|i| i.viewport().inner_rect)
        && let Some(p) = desktop_pointer(ctx)
    {
        return Some(p - rect.min.to_vec2());
    }
    ctx.pointer_hover_pos()
}

impl Parfait {
    pub(crate) fn file_drop_input(&mut self, ctx: &egui::Context) {
        self.receive_drop(ctx, false);
    }

    pub(crate) fn detached_brush_drop(
        &mut self,
        ctx: &egui::Context,
        enabled: bool,
    ) {
        if crate::file_dialog::input_blocked(ctx) {
            crate::file_dialog::clear_input(ctx);
            return;
        }
        if !enabled {
            if ctx.input(|i| !i.raw.dropped_files.is_empty()) {
                ctx.input_mut(|i| i.raw.dropped_files.clear());
                self.notice =
                    Some("현재 편집이나 팔레트 이동을 마쳐 주세요.".into());
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            return;
        }
        self.receive_drop(ctx, true);
        self.drop_overlay(ctx, true);
    }

    fn receive_drop(&mut self, ctx: &egui::Context, detached: bool) {
        let files = ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files));
        if files.is_empty() {
            return;
        }
        let content = Contents::inspect(files.iter().map(|f| Some(f.path())));
        let palette = self.tip_import.reviewing_files()
            || self.tip_import.browsing_formats()
            || detached
            || pointer(ctx).is_some_and(|p| self.over_brush_palette(ctx, p));
        let route = content.route(palette);
        if detached {
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            if matches!(route, Route::Layout | Route::Art | Route::Preset(_)) {
                self.notice = Some(
                    "그림과 배치·설정 파일은 메인 창에 놓아 주세요.".into(),
                );
                return;
            }
        }
        match route {
            Route::Reject(reason) => self.notice = Some(reason.into()),
            Route::Tips => {
                let paths: Vec<_> =
                    files.iter().map(|f| f.path().to_owned()).collect();
                self.start_tip_import(&paths, ctx);
            }
            Route::Preset(kind) => self.with_format_hub_closed(|app| {
                let path = files[0].path();
                match kind {
                    PresetKind::Preferences => {
                        app.preview_preference_file(ctx, path)
                    }
                    PresetKind::Shortcuts => app.preview_keymap_drop(ctx, path),
                    PresetKind::Skin => app.preview_skin_drop(ctx, path),
                    PresetKind::Swatches => app.preview_swatch_drop(ctx, path),
                }
            }),
            Route::Layout => self.with_format_hub_closed(|app| {
                if let Some(reason) = app.layout_drop_reason(files.len()) {
                    app.notice = Some(reason.into());
                    return;
                }
                app.execute_command(Command::WorkspaceFiles, ctx);
                if let Some(dialog) = app.layouts.dialog.as_mut() {
                    dialog.preview_file(files[0].path(), ctx.content_rect());
                }
            }),
            Route::Art => {
                let paths = files
                    .into_iter()
                    .map(|file| file.path().to_path_buf())
                    .collect();
                if let Err(error) = self.queue_artwork_files(paths) {
                    self.notice =
                        Some(format!("파일을 열 수 없습니다: {error:#}"));
                }
            }
        }
    }

    pub(super) fn drop_overlay(&mut self, ctx: &egui::Context, detached: bool) {
        let preview = self.file_opens.preview_drop && !detached;
        let content = if preview {
            Contents { count: 3, tips: 1, images: 2, ..Default::default() }
        } else {
            ctx.input(|i| {
                Contents::inspect(
                    i.raw.hovered_files.iter().map(|f| f.path.as_deref()),
                )
            })
        };
        let count = content.count;
        if count == 0 {
            return;
        }
        let adding = self.tip_import.reviewing_files();
        let browsing = adding || self.tip_import.browsing_formats();
        let bounds = if detached || browsing {
            Some(ctx.content_rect())
        } else {
            self.brush_drop_rect(ctx)
        };
        let compatible = content.images + content.tips == count;
        if !detached && bounds.is_some() && compatible {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        let target = bounds.filter(|_| {
            detached
                || browsing
                || preview
                || pointer(ctx).is_some_and(|p| self.over_brush_palette(ctx, p))
        });
        let route = content.route(target.is_some());
        let mut message = None;
        if !detached && matches!(route, Route::Preset(_) | Route::Layout) {
            self.with_format_hub_closed(|app| {
                message = match route {
                    Route::Preset(PresetKind::Shortcuts) => {
                        app.keymap_drop_reason(ctx)
                    }
                    Route::Preset(PresetKind::Preferences) => {
                        app.profile_drop_reason()
                    }
                    Route::Preset(PresetKind::Swatches) => {
                        app.swatch_drop_reason(ctx)
                    }
                    Route::Preset(PresetKind::Skin) => {
                        app.skin_drop_reason(ctx)
                    }
                    Route::Layout => app.layout_drop_reason(count),
                    _ => None,
                };
            });
        }
        let (title, hint): (String, &str) = match route {
            Route::Tips => {
                let reason = if adding {
                    self.tip_capacity_reason().or_else(|| {
                        self.tip_import.additional_file_reason(count)
                    })
                } else if browsing {
                    self.tip_capacity_reason()
                } else {
                    self.tip_import_reason()
                };
                let title = if let Some(reason) = reason {
                    reason.into()
                } else if adding {
                    format!("검토 목록에 파일 {count}개 추가")
                } else {
                    format!("{count}개를 브러시로 가져오기")
                };
                let hint = if content.kpp > 0 && content.sut > 0 {
                    "KPP·SUT 제외 · 지원하는 팁만 검토"
                } else if content.kpp > 0 {
                    "KPP 제외 · 지원하는 팁만 검토"
                } else if content.sut > 0 {
                    "SUT 제외 · 지원하는 팁만 검토"
                } else if content.has_painting {
                    "ORA·KRA 통합 이미지만 사용\nStored composite only"
                } else if content.has_psd {
                    "PSD 통합 이미지만 사용\nStored composite only"
                } else {
                    "끝 모양과 획 미리보기\nImport brush tips"
                };
                (title, hint)
            }
            Route::Reject(reason) if content.preset.is_some() => {
                (reason.into(), "Drop one swatch or settings file at a time")
            }
            Route::Reject(reason) => {
                (reason.into(), "보조 도구 → 가져오기 · Import brush tips")
            }
            _ if detached => (
                "그림과 배치·설정 파일은 메인 창에 놓아 주세요.".into(),
                "보조 도구 · Brush tips",
            ),
            Route::Preset(kind) => {
                let title = message.unwrap_or(match kind {
                    PresetKind::Shortcuts => "단축키 변경 내용 미리보기",
                    PresetKind::Preferences => "환경 설정 변경 내용 미리보기",
                    PresetKind::Swatches => {
                        "새 컬러 세트 미리보기 · 저장 시 적용"
                    }
                    PresetKind::Skin => "스킨·밝기·강조색 미리보기",
                });
                (title.into(), kind.hint())
            }
            Route::Layout => (
                message.unwrap_or("워크스페이스 배치 미리 보기").into(),
                ".playout · Workspace files",
            ),
            Route::Art => (
                if !self.dialog_open() && self.tabs.enabled {
                    format!("{count}개 파일을 새 탭으로 열기")
                } else {
                    "현재 편집 창을 마친 뒤 파일을 놓아 주세요".into()
                },
                if content.has_painting {
                    "ORA·KRA 통합 이미지만 열기\nStored composite only"
                } else {
                    "Parfait · PSD · PNG · JPEG · BMP · TIFF · TGA · WebP · ORA · KRA"
                },
            ),
        };
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("file_drop_target"),
        ));
        let accent = ctx.global_style().visuals.selection.stroke.color;
        let icon = match route {
            Route::Tips => Some(Icon::ImportBrushes),
            Route::Preset(PresetKind::Shortcuts) => Some(Icon::ShortcutPresets),
            Route::Preset(PresetKind::Preferences) => {
                Some(Icon::PreferencePresets)
            }
            Route::Preset(PresetKind::Swatches) => Some(Icon::Swatches),
            Route::Preset(PresetKind::Skin) => Some(Icon::Palette),
            Route::Layout => Some(Icon::WorkspaceFiles),
            _ => None,
        };
        let focus = target.filter(|_| compatible || detached);
        if let Some(slot) = focus {
            let rect = slot.shrink(2.);
            painter.rect_filled(rect, 4., Color32::from_black_alpha(118));
            painter.rect_stroke(
                rect,
                4.,
                egui::Stroke::new(2., accent),
                egui::StrokeKind::Inside,
            );
            drop_card(&painter, rect, &title, hint, accent, icon);
        } else {
            let rect = ctx.content_rect().shrink(8.);
            painter.rect_filled(rect, 4., Color32::from_black_alpha(145));
            painter.rect_stroke(
                rect,
                4.,
                egui::Stroke::new(2., accent),
                egui::StrokeKind::Inside,
            );
            drop_card(&painter, rect, &title, hint, accent, icon);
            if compatible
                && content.images > 0
                && let Some(slot) = bounds
                && !self.dialog_open()
            {
                let rect = slot.shrink(2.);
                painter.rect_stroke(
                    rect,
                    4.,
                    egui::Stroke::new(2., accent),
                    egui::StrokeKind::Inside,
                );
                if !rect.intersects(Rect::from_center_size(
                    ctx.content_rect().center(),
                    egui::vec2(390., 130.),
                )) {
                    drop_card(
                        &painter,
                        rect,
                        "브러시로 가져오기",
                        "여기에 놓기 · Brush tips",
                        accent,
                        Some(Icon::ImportBrushes),
                    );
                }
            }
        }
    }
}

fn drop_card(
    p: &egui::Painter,
    rect: Rect,
    title: &str,
    hint: &str,
    accent: Color32,
    kind: Option<Icon>,
) {
    if rect.width() < 32. || rect.height() < 26. {
        return;
    }
    let p = p.with_clip_rect(rect);
    let width = (rect.width() - 28.).clamp(1., 370.);
    let size = if width < 250. { 15. } else { 19. };
    let wrap = |s: &str, size, color| {
        let mut job = egui::text::LayoutJob::simple(
            s.into(),
            egui::FontId::proportional(size),
            color,
            width,
        );
        job.halign = egui::Align::Center;
        p.layout_job(job)
    };
    let title = wrap(title, size, Color32::WHITE);
    let hint = wrap(hint, 13., Color32::LIGHT_GRAY);
    let detail = title.size().y + hint.size().y + 30. <= rect.height();
    let height = title.size().y + if detail { hint.size().y + 10. } else { 0. };
    let icon =
        if kind.is_some() && height + 56. <= rect.height() { 32. } else { 0. };
    let center = rect.center();
    let card = Rect::from_center_size(
        center,
        egui::vec2(
            title.size().x.max(if detail { hint.size().x } else { 0. }) + 20.,
            height + icon + 18.,
        ),
    );
    p.rect_filled(card, 5., Color32::from_rgb(32, 35, 43));
    p.rect_stroke(
        card,
        5.,
        egui::Stroke::new(1., accent),
        egui::StrokeKind::Inside,
    );
    let top = center.y - (height - icon) / 2.;
    if let Some(kind) = kind.filter(|_| icon > 0.) {
        let center = egui::pos2(center.x, top - 20.);
        let bounds = Rect::from_center_size(center, egui::Vec2::splat(24.));
        if !crate::widgets::tool_icons::paint(&p, bounds, kind, accent, 24.) {
            p.text(
                center,
                egui::Align2::CENTER_CENTER,
                kind.glyph(),
                egui::FontId::new(22., egui::FontFamily::Name("icons".into())),
                accent,
            );
        }
    }
    p.galley(egui::pos2(center.x, top), title, Color32::WHITE);
    if detail {
        p.galley(
            egui::pos2(center.x, top + height - hint.size().y),
            hint,
            Color32::LIGHT_GRAY,
        );
    }
}
