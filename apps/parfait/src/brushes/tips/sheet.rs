//! Split one decoded source on the import worker. The scaled preview is never
//! sampled for the new masks, and cancelling leaves the parent review intact.
use super::{
    Arc, Batch, BrushTip, Item, Ordering, Parfait, Result, Review, Source,
    egui, ensure, formats, masks, widgets,
};
use egui::{Color32, Rect, Ui, pos2, vec2};
use image::{DynamicImage, GenericImageView};
mod layout;
use layout::{Insets, Layout};

pub(super) struct Sheet {
    image: Arc<DynamicImage>,
    pub(super) grid: [u32; 2],
    insets: Insets,
    expanded: bool,
    pub(super) open: bool,
    preview: Option<(usize, egui::TextureHandle)>,
    channel: Option<usize>,
    keys: widgets::dialog_keys::DialogKeys,
    pub(super) error: Option<String>,
}

struct Split {
    image: Arc<DynamicImage>,
    layout: Layout,
    name: String,
    filename: String,
    source: Source,
    channel: usize,
    spacing: f32,
}

impl Split {
    fn read(
        self,
        stop: &super::AtomicBool,
        progress: &std::sync::atomic::AtomicUsize,
    ) -> Result<Batch> {
        let [w, h] = self.layout.cell;
        let mut items = vec![];
        let mut empty = Vec::new();
        let check = || {
            ensure!(!stop.load(Ordering::Relaxed), "분할 취소");
            Ok(())
        };
        let base: String = self.name.chars().take(28).collect();
        for n in 0..self.layout.count {
            check()?;
            let [left, top] = self.layout.origin(n);
            let cell = masks::cell(
                w,
                h,
                |x, y| self.image.get_pixel(left + x, top + y).0,
                &check,
            )?;
            progress.store(n as usize + 1, Ordering::Relaxed);
            if let Some((sample, masks)) = cell {
                let active = masks.active;
                let mut cell = formats::make_item(
                    self.source,
                    format!("{base} {:02}", n + 1),
                    &self.filename,
                    sample,
                    Some(self.spacing),
                    Some(masks),
                );
                if active == self.channel || cell.set_mask(Some(self.channel)) {
                    items.push(cell);
                    continue;
                }
            }
            empty.push((n + 1).to_string());
        }
        check()?;
        ensure!(
            !items.is_empty(),
            "선택한 마스크에 칠할 수 있는 칸이 없습니다."
        );
        let mut warnings = Vec::new();
        if !empty.is_empty() {
            warnings.push(format!(
                "{} · {} 마스크에서 빈 칸 {}개 제외 · {}",
                self.filename,
                masks::LABELS[self.channel].0,
                empty.len(),
                empty.join(", ")
            ));
        }
        Ok(Batch {
            budget: Default::default(),
            raster: None,
            items,
            files: 1,
            warnings,
        })
    }
}

impl Sheet {
    pub(super) fn bytes(&self) -> u64 {
        self.image.as_bytes().len() as u64
    }

    pub(super) fn new(image: DynamicImage, filename: &str) -> Self {
        let (w, h) = image.dimensions();
        let divisor =
            |n: u32| (2..=128).find(|d| n.is_multiple_of(*d)).unwrap_or(1);
        let mut grid = [divisor(w), divisor(h)];
        if grid[0] * grid[1] > formats::MAX_TIPS as u32 {
            grid[1] = 1;
        }
        // Only suggest the grid encoded in our default export name if both
        // dimensions still match. This never starts a split automatically.
        if let Some(stem) =
            std::path::Path::new(filename).file_stem().and_then(|v| v.to_str())
            && let Some((x, y)) = stem
                .strip_prefix("Parfait-sheet-")
                .and_then(|s| s.split_once('x'))
            && let (Ok(x), Ok(y)) = (x.parse::<u32>(), y.parse::<u32>())
            && let Ok(layout) = Insets::default().layout([w, h], [x, y])
            && layout.cell[0] == layout.cell[1]
        {
            grid = [x, y];
        }
        Self {
            image: Arc::new(image),
            grid,
            insets: Insets::default(),
            expanded: false,
            open: false,
            preview: None,
            channel: None,
            keys: Default::default(),
            error: None,
        }
    }

    pub(super) fn set_insets(
        &mut self,
        [left, top, right, bottom, x, y]: [u32; 6],
    ) {
        self.insets =
            Insets { start: [left, top], end: [right, bottom], gap: [x, y] };
        self.expanded = true;
    }

    fn layout(&self) -> Result<Layout> {
        self.insets.layout([self.image.width(), self.image.height()], self.grid)
    }

    pub(super) fn begin(&mut self) {
        self.channel = None;
        self.error = None;
        self.open = true;
    }

    fn preview(
        &mut self,
        ui: &mut Ui,
        item: &Item,
        channel: usize,
        height: f32,
        layout: Option<&Layout>,
    ) {
        let BrushTip::Image { width, mask, .. } = &item.preset.brush.tip else {
            return;
        };
        let masks = item.masks.as_ref().unwrap();
        let mask = masks.other[channel].as_ref().unwrap_or(mask);
        let side = *width;
        let (w, h) = self.image.dimensions();
        let longest = w.max(h);
        let scaled = |n: u32| ((n * side + longest / 2) / longest).max(1);
        let (sx, sy) = (scaled(w), scaled(h));
        if self.preview.as_ref().is_none_or(|(i, _)| *i != channel) {
            let mut img = egui::ColorImage::filled(
                [sx as usize, sy as usize],
                Color32::TRANSPARENT,
            );
            for y in 0..sy {
                let start =
                    ((y + (side - sy) / 2) * side + (side - sx) / 2) as usize;
                for x in 0..sx {
                    img.pixels[(y * sx + x) as usize] =
                        Color32::from_white_alpha(mask[start + x as usize]);
                }
            }
            self.preview = Some((
                channel,
                ui.ctx().load_texture(
                    "brush-sheet",
                    img,
                    egui::TextureOptions::LINEAR,
                ),
            ));
        }
        let (area, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        let size = vec2(w as f32, h as f32);
        let frame = Rect::from_center_size(
            area.center(),
            size * (area.shrink(4.).size() / size).min_elem(),
        );
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 4., ui.visuals().extreme_bg_color);
        painter.rect_filled(frame, 0., Color32::from_gray(49));
        painter.image(
            self.preview.as_ref().unwrap().1.id(),
            frame,
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
        let Some(layout) = layout else { return };
        let point = |x: u32, y: u32| {
            frame.min + frame.size() * vec2(x as f32, y as f32) / size
        };
        let stroke = egui::Stroke::new(1., ui.visuals().selection.stroke.color);
        let shade = |left, top, right, bottom| {
            if left < right && top < bottom {
                painter.rect_filled(
                    Rect::from_min_max(point(left, top), point(right, bottom)),
                    0.,
                    Color32::from_black_alpha(170),
                );
            }
        };
        let [cw, ch] = layout.cell;
        let [first_x, first_y] = layout.origin(0);
        let [last_x, last_y] = layout.origin(layout.count - 1);
        shade(0, 0, w, first_y);
        shade(0, last_y + ch, w, h);
        shade(0, first_y, first_x, last_y + ch);
        shade(last_x + cw, first_y, w, last_y + ch);
        for n in 0..layout.count {
            let [x, y] = layout.origin(n);
            if x > first_x {
                let [prev, _] = layout.origin(n - 1);
                shade(prev + cw, y, x, y + ch);
            } else if y > first_y {
                let [_, prev] = layout.origin(n - 1);
                shade(first_x, prev + ch, last_x + cw, y);
            }
            painter.rect_stroke(
                Rect::from_min_max(point(x, y), point(x + cw, y + ch)),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
    }

    fn show(&mut self, ui: &mut Ui, item: &Item) -> Option<bool> {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(234., 468.));
        ui.spacing_mut().item_spacing = vec2(6., 7.);
        let apply = self.keys.apply_shortcut(ui.ctx());
        let (w, h) = self.image.dimensions();
        let masks = item.masks.as_ref().unwrap();
        let mut channel = self.channel.unwrap_or(masks.active);
        ui.horizontal_wrapped(|ui| {
            ui.strong("브러시 시트 분할");
            ui.weak(format!("{w} × {h} px"));
        });
        ui.add(egui::Label::new(&item.filename).truncate())
            .on_hover_text(&item.filename);
        ui.separator();
        let old = (self.grid, self.insets);
        ui.horizontal_wrapped(|ui| {
            for (i, label, hint) in [
                (0, "열", "가로 칸 수 · Columns"),
                (1, "행", "세로 칸 수 · Rows"),
            ] {
                let field = ui.label(label);
                ui.add(
                    egui::DragValue::new(&mut self.grid[i])
                        .range(1..=128)
                        .speed(0.1),
                )
                .labelled_by(field.id)
                .on_hover_text(hint);
            }
            let swap = widgets::icon(
                ui,
                widgets::Icon::SwapDimensions,
                false,
                "행과 열 바꾸기 · Swap rows and columns",
            );
            if swap.clicked() {
                self.grid.swap(0, 1);
            }
            let text = if !self.expanded && self.insets != Insets::default() {
                "여백·간격 설정됨"
            } else {
                "여백·간격"
            };
            let toggle = ui
                .selectable_label(self.expanded, text)
                .on_hover_text("바깥 여백과 칸 사이 간격 · Margins and gaps");
            if toggle.clicked() {
                self.expanded = !self.expanded;
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("sheet", "swap")), swap.rect);
                d.insert_temp(egui::Id::new(("sheet", "options")), toggle.rect);
            });
        });
        ui.horizontal_wrapped(|ui| {
            for (i, (label, hint)) in masks::LABELS.into_iter().enumerate() {
                let enabled = i == masks.active || masks.other[i].is_some();
                let option = ui
                    .add_enabled(
                        enabled,
                        egui::Button::selectable(channel == i, label),
                    )
                    .on_hover_text(hint)
                    .on_disabled_hover_text("칠할 부분 없음 · Empty mask");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("sheet-mask", label)),
                        option.rect,
                    )
                });
                if option.clicked() {
                    channel = i;
                    self.channel = Some(i);
                    self.error = None;
                }
            }
        });
        let room = (screen.y - ui.min_rect().height() - 116.).max(75.);
        let valid = egui::ScrollArea::vertical()
            .max_height(room)
            .show(ui, |ui| {
                let start = ui.cursor().top();
                if self.expanded {
                    self.insets.controls(ui, [w, h], self.grid);
                }
                if (self.grid, self.insets) != old {
                    self.error = None;
                }
                if let Some(message) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
                let layout = self.layout();
                match &layout {
                    Ok(layout) => {
                        let [x, y] = layout.cell;
                        ui.label(format!(
                            "{}칸  ·  한 칸 {x} × {y} px",
                            layout.count
                        ));
                    }
                    Err(e) => {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            e.to_string(),
                        );
                    }
                }
                let free = room - (ui.cursor().top() - start);
                self.preview(
                    ui,
                    item,
                    channel,
                    (free - 68.).clamp(98., 255.),
                    layout.as_ref().ok(),
                );
                ui.weak(
                    "왼쪽 위부터 가로 순서로 나눕니다. 빈 칸은 건너뜁니다.",
                );
                layout.is_ok()
            })
            .inner;
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "취소", 76.)
                .on_hover_text("Esc · Cancel")
                .clicked()
            {
                return Some(false);
            }
            let confirm = ui
                .add_enabled_ui(valid, |ui| {
                    widgets::primary_button(ui, "분할 검토", 126.)
                })
                .inner
                .on_hover_text(format!(
                    "Split and review · {}",
                    widgets::dialog_keys::APPLY
                ));
            (valid && (confirm.clicked() || apply)).then_some(true)
        })
        .inner
    }
}

impl Review {
    pub(super) fn sheet_ui(&mut self, app: &mut Parfait, ctx: &egui::Context) {
        let sheet = self.sheet.as_mut().unwrap();
        let item = &self.items[0];
        let result = egui::Modal::new(egui::Id::new("split-brush-sheet"))
            .show(ctx, |ui| sheet.show(ui, item));
        if result.inner == Some(true)
            && let Ok(layout) = sheet.layout()
        {
            let split = Split {
                image: sheet.image.clone(),
                layout,
                name: item.preset.name.clone(),
                filename: item.filename.clone(),
                source: item.source,
                channel: sheet
                    .channel
                    .unwrap_or(item.masks.as_ref().unwrap().active),
                spacing: item.preset.brush.spacing,
            };
            let total = split.layout.count as usize;
            sheet.error = app
                .spawn_tip_job(total, ctx, move |stop, progress| {
                    split.read(stop, progress)
                })
                .err()
                .map(|e| e.to_string());
        } else if result.inner == Some(false) || result.should_close() {
            sheet.open = false;
            sheet.channel = None;
            sheet.error = None;
            ctx.request_repaint();
        }
    }
}
