//! One PNG of the saved, unrotated masks. Positions are shared by the
//! lightweight preview and the background writer, never sampled from the UI.
use super::super::{BrushTip, Item};
use super::{AtomicBool, AtomicUsize, Ordering, Result, egui, ensure};
use crate::{brushes::Preset, widgets};
use egui::{Color32, Rect, Ui, pos2, vec2};
use image::ImageEncoder;
use std::io::Write;

#[derive(Clone, Copy)]
pub(in crate::brushes::tips) struct Grid {
    side: u32,
    count: u32,
    columns: u32,
    paper: bool,
}

impl Grid {
    pub(in crate::brushes::tips) fn new(items: &[Item]) -> Self {
        let mut count = 0;
        let mut side = 1;
        for item in items.iter().filter(|item| item.selected) {
            count += 1;
            side = side.max(item.original[0].max(item.original[1]) as u32);
        }
        Self {
            side,
            count,
            columns: (count as f32).sqrt().ceil().max(1.) as u32,
            paper: false,
        }
    }
    // Both axes must fit the raster import limit, even for 64 large tips.
    fn columns_range(self) -> std::ops::RangeInclusive<u32> {
        let max_axis = 8192 / self.side;
        self.count.div_ceil(max_axis)..=self.count.min(max_axis)
    }

    fn rows(self) -> u32 {
        self.count.div_ceil(self.columns)
    }
    fn size(self) -> [u32; 2] {
        [self.columns * self.side, self.rows() * self.side]
    }
    fn origin(self, n: u32, w: u32, h: u32) -> [u32; 2] {
        [
            n % self.columns * self.side + (self.side - w) / 2,
            n / self.columns * self.side + (self.side - h) / 2,
        ]
    }
    pub(super) fn filename(self) -> String {
        format!("Parfait-sheet-{}x{}.png", self.columns, self.rows())
    }
    pub(super) fn write(
        self,
        writer: impl Write,
        presets: &[Preset],
        stop: &AtomicBool,
        done: &AtomicUsize,
    ) -> Result<()> {
        ensure!(
            (1..=64).contains(&self.count)
                && presets.len() == self.count as usize
                && (1..=256).contains(&self.side)
                && (1..=self.count).contains(&self.columns),
            "시트 크기와 브러시 선택을 확인하세요."
        );
        let [w, h] = self.size();
        ensure!(w <= 8192 && h <= 8192, "시트의 한 변은 최대 8192px입니다.");
        let channels = if self.paper { 1 } else { 2 };
        let mut pixels =
            vec![if self.paper { 255 } else { 0 }; (w * h * channels) as usize];
        for (i, preset) in presets.iter().enumerate() {
            ensure!(!stop.load(Ordering::Acquire), "저장을 취소했습니다.");
            let BrushTip::Image { width, height, mask } = &preset.brush.tip
            else {
                anyhow::bail!("이미지 팁이 필요합니다.");
            };
            ensure!(
                preset.brush.validate()
                    && (*width).max(*height) <= self.side
                    && mask.iter().any(|&a| a > 0),
                "‘{}’의 브러시 끝이 비었거나 크기가 잘못되었습니다.",
                preset.name
            );
            let [x, y] = self.origin(i as u32, *width, *height);
            for (row, src) in mask.chunks_exact(*width as usize).enumerate() {
                let start = (((y + row as u32) * w + x) * channels) as usize;
                for (col, &a) in src.iter().enumerate() {
                    if self.paper {
                        pixels[start + col] = 255 - a;
                    } else {
                        pixels[start + 2 * col + 1] = a;
                    }
                }
            }
            done.store(i + 1, Ordering::Relaxed);
        }
        image::codecs::png::PngEncoder::new(writer).write_image(
            &pixels,
            w,
            h,
            if self.paper {
                image::ExtendedColorType::L8
            } else {
                image::ExtendedColorType::La8
            },
        )?;
        Ok(())
    }

    fn preview(self, ui: &mut Ui, items: &mut [Item], height: f32) -> bool {
        let [w, h] = self.size();
        let (area, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        let size = vec2(w as f32, h as f32);
        let scale = (area.shrink(5.).size() / size).min_elem();
        let frame = Rect::from_center_size(area.center(), size * scale);
        let p = ui.painter_at(area);
        p.rect_filled(area, 4., ui.visuals().extreme_bg_color);
        p.rect_filled(frame, 0., Color32::WHITE);
        if !self.paper {
            let p = p.with_clip_rect(frame.intersect(p.clip_rect()));
            for y in 0..(frame.height() / 10.).ceil() as usize {
                for x in
                    (y % 2..(frame.width() / 10.).ceil() as usize).step_by(2)
                {
                    p.rect_filled(
                        Rect::from_min_size(
                            frame.min + vec2(x as f32, y as f32) * 10.,
                            vec2(10., 10.),
                        ),
                        0.,
                        Color32::from_gray(203),
                    );
                }
            }
        }
        let mut budget = 4;
        let mut pending = false;
        for (i, item) in items.iter_mut().filter(|i| i.selected).enumerate() {
            let [x, y] = self.origin(
                i as u32,
                item.original[0] as u32,
                item.original[1] as u32,
            );
            if item.texture.is_none() {
                if budget == 0 {
                    pending = true;
                    continue;
                }
                budget -= 1;
                item.texture = Some(ui.ctx().load_texture(
                    "sheet-tip",
                    crate::brushes::library_tip_image(&item.preset.brush),
                    egui::TextureOptions::LINEAR,
                ));
            }
            let texture = item.texture.as_ref().unwrap();
            let rect = Rect::from_min_size(
                frame.min + vec2(x as f32, y as f32) * scale,
                texture.size_vec2() * scale,
            );
            p.image(
                texture.id(),
                rect,
                Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                Color32::BLACK,
            );
            ui.interact(rect, ui.id().with(i), egui::Sense::hover())
                .on_hover_text(&item.preset.name);
        }
        let line = egui::Stroke::new(1., Color32::from_black_alpha(75));
        for x in 1..self.columns {
            p.vline(
                frame.left() + (x * self.side) as f32 * scale,
                frame.y_range(),
                line,
            );
        }
        for y in 1..self.rows() {
            p.hline(
                frame.x_range(),
                frame.top() + (y * self.side) as f32 * scale,
                line,
            );
        }
        pending
    }

    pub(in crate::brushes::tips) fn ui(
        &mut self,
        ui: &mut Ui,
        items: &mut [Item],
        pending: &mut bool,
        apply: bool,
    ) -> Option<bool> {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(238., 476.));
        ui.spacing_mut().item_spacing = vec2(6., 7.);
        ui.horizontal_wrapped(|ui| {
            ui.strong("PNG 시트 내보내기");
            ui.weak(format!("이미지 팁 {}개", self.count));
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("열");
            let range = self.columns_range();
            ui.add(
                egui::DragValue::new(&mut self.columns).range(range).speed(0.1),
            )
            .labelled_by(label.id)
            .on_hover_text("열 수 · Columns · 최대 8192px");
            ui.label(format!("×  {}행", self.rows()));
            ui.separator();
            for (paper, text, tip) in [
                (false, "투명", "검은색과 알파 · Transparent"),
                (true, "흰 배경", "흰색 위에 검은색 · White paper"),
            ] {
                let _button = ui
                    .selectable_value(&mut self.paper, paper, text)
                    .on_hover_text(tip);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("sheet-paper", text)),
                        _button.rect,
                    )
                });
            }
        });
        let [w, h] = self.size();
        let blank = self.columns * self.rows() - self.count;
        let mut summary = format!("{w} × {h} px  ·  한 칸 {} px", self.side);
        if blank != 0 {
            summary.push_str(&format!("  ·  빈 칸 {blank}개"));
        }
        ui.label(summary);
        let room = (screen.y - ui.min_rect().height() - 108.).max(60.);
        egui::ScrollArea::vertical().max_height(room).show(ui, |ui| {
            *pending = self.preview(ui, items, (room - 125.).clamp(104., 270.));
            ui.label(
                "원래 크기로 칸 가운데에 놓습니다. 안내선은 저장하지 않습니다.",
            );
            ui.weak("이름·간격·필압을 유지하려면 ZIP에서 PBRUSH를 선택하세요.");
        });
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "뒤로", 76.)
                .on_hover_text("선택 유지 · Back · Esc")
                .clicked()
            {
                return Some(false);
            }
            let save =
                widgets::primary_button(ui, "PNG 저장…", 144.).on_hover_text(
                    format!("Save sheet · {}", widgets::dialog_keys::APPLY),
                );
            (save.clicked() || apply).then_some(true)
        })
        .inner
    }
}

#[test]
fn png_sheet_refuses_oversized_empty_and_cancelled_output_before_writing() {
    let grid = Grid { side: 256, count: 64, columns: 8, paper: false };
    assert_eq!(grid.columns_range(), 2..=32);
    let stop = AtomicBool::new(false);
    let done = AtomicUsize::new(0);
    let mut bytes = Vec::new();
    let mut preset = crate::brushes::defaults().pop().unwrap();
    let large = Grid { columns: 1, ..grid };
    assert!(
        large
            .write(&mut bytes, &vec![preset.clone(); 64], &stop, &done)
            .is_err()
    );
    let one = Grid { count: 1, columns: 1, ..grid };
    stop.store(true, Ordering::Release);
    assert!(
        one.write(&mut bytes, std::slice::from_ref(&preset), &stop, &done)
            .is_err()
    );
    stop.store(false, Ordering::Release);
    preset.brush.tip = BrushTip::Image {
        width: 1,
        height: 1,
        mask: std::sync::Arc::new(vec![0]),
    };
    assert!(one.write(&mut bytes, &[preset], &stop, &done).is_err());
    assert_eq!(done.load(Ordering::Relaxed), 0);
    assert!(bytes.is_empty());
}
