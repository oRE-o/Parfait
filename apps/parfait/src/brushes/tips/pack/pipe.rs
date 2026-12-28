//! One-dimensional GIMP image pipes, in explicit brush order.
//! https://developer.gimp.org/core/standards/gih/
use super::super::{BrushTip, Item};
use super::{
    AtomicBool, AtomicUsize, Format, Ordering, Result, egui, ensure, export,
};
use crate::{
    brushes::{Preset, brush_label, library_tip_image},
    widgets,
};
use egui::{Color32, Rect, Ui, vec2};
use std::io::Write;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Sequential,
    Random,
    Pressure,
}

impl Mode {
    fn key(self) -> &'static str {
        match self {
            Self::Sequential => "incremental",
            Self::Random => "random",
            Self::Pressure => "pressure",
        }
    }
}

#[derive(Clone)]
pub(in crate::brushes::tips) struct Pipe {
    title: String,
    mode: Mode,
    order: Vec<usize>,
}

impl Pipe {
    pub(super) fn new(items: &[Item]) -> Self {
        Self {
            title: "Parfait".into(),
            mode: Mode::Sequential,
            order: items
                .iter()
                .enumerate()
                .filter_map(|(i, item)| item.selected.then_some(i))
                .collect(),
        }
    }

    fn valid_name(&self) -> bool {
        !self.title.trim().is_empty()
            && self.title.len() <= 128
            && !self.title.chars().any(char::is_control)
    }

    pub(super) fn selected(&self, items: &[Item]) -> Result<Vec<Preset>> {
        ensure!(self.valid_name(), "묶음 이름을 확인하세요.");
        ensure!(
            (1..=64).contains(&self.order.len())
                && self.order.len()
                    == items.iter().filter(|i| i.selected).count(),
            "선택한 팁 수를 확인하세요."
        );
        let mut seen = std::collections::HashSet::new();
        self.order
            .iter()
            .map(|&index| {
                ensure!(
                    items.get(index).is_some_and(|i| i.selected)
                        && seen.insert(index),
                    "선택한 팁 순서를 확인하세요."
                );
                Ok(items[index].preset.clone())
            })
            .collect()
    }

    pub(super) fn write(
        &self,
        mut file: impl Write,
        presets: &[Preset],
        stop: &AtomicBool,
        done: &AtomicUsize,
    ) -> Result<()> {
        let n = presets.len();
        ensure!(
            self.valid_name() && (1..=64).contains(&n) && n == self.order.len(),
            "GIH 이름과 팁 수를 확인하세요."
        );
        ensure!(!stop.load(Ordering::Acquire), "저장을 취소했습니다.");
        let mut w = 0;
        let mut h = 0;
        for p in presets {
            let BrushTip::Image { width, height, .. } = &p.brush.tip else {
                anyhow::bail!("GIH에는 이미지 팁이 필요합니다.");
            };
            w = w.max(*width);
            h = h.max(*height);
        }
        // Each embedded GBR keeps its own size and spacing. One cell per
        // layer lets editors use the largest bounds without changing pixels.
        let step = export::gbr_spacing(&presets[0]);
        let mode = self.mode.key();
        writeln!(file, "{}", self.title.trim())?;
        writeln!(
            file,
            "{n} ncells:{n} cellwidth:{w} cellheight:{h} step:{step} dim:1 cols:1 rows:1 placement:constant rank0:{n} sel0:{mode}"
        )?;
        for (index, preset) in presets.iter().enumerate() {
            ensure!(!stop.load(Ordering::Acquire), "저장을 취소했습니다.");
            let (_, cell) = export::pack_member(preset.clone(), Format::Gbr)?;
            file.write_all(&cell)?;
            done.store(index + 1, Ordering::Relaxed);
        }
        Ok(())
    }

    fn preview_row(
        ui: &mut Ui,
        item: &mut Item,
        name: &str,
        budget: &mut usize,
        pending: &mut bool,
    ) -> Rect {
        let (rect, _) =
            ui.allocate_exact_size(vec2(40., 40.), egui::Sense::hover());
        ui.painter().rect_filled(rect, 4., Color32::from_gray(49));
        if item.texture.is_none() && *budget > 0 {
            *budget -= 1;
            item.texture = Some(ui.ctx().load_texture(
                "pipe-tip",
                library_tip_image(&item.preset.brush),
                egui::TextureOptions::LINEAR,
            ));
        }
        if let Some(texture) = &item.texture {
            let size = texture.size_vec2();
            egui::Image::new(texture).paint_at(
                ui,
                Rect::from_center_size(
                    rect.center(),
                    size * (36. / size.max_elem()),
                ),
            );
        } else {
            *pending = true;
        }

        let [w, h] = item.mask_size();
        let spacing = export::gbr_spacing(&item.preset);
        let text = format!("{name}\n{w} × {h} px · {spacing}%");
        let width = (ui.available_width() - 64.).max(30.);
        let font = egui::TextStyle::Button.resolve(ui.style());
        let color = ui.visuals().text_color();
        let galley =
            crate::brushes::fit_brush_name(ui, name, width, font, color);
        let (area, response) =
            ui.allocate_exact_size(vec2(width, 42.), egui::Sense::hover());
        ui.painter().galley(
            egui::pos2(area.left(), area.center().y - galley.size().y / 2.),
            galley,
            color,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &text)
        });
        response.on_hover_text(text);
        rect
    }

    fn list(
        &mut self,
        ui: &mut Ui,
        items: &mut [Item],
        pending: &mut bool,
        height: f32,
    ) {
        let mut movement = None;
        let mut budget = 4;
        *pending = false;
        egui::ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(height.min(56.))
            .auto_shrink([false, true])
            .show_rows(ui, 42., self.order.len(), |ui, range| {
                for rank in range {
                    let item = &mut items[self.order[rank]];
                    ui.push_id(rank, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.;
                            ui.add_sized(
                                [34., 42.],
                                egui::Label::new(format!("{:02}", rank + 1)),
                            );
                            let name =
                                brush_label(&item.preset.name).into_owned();
                            let rect = Self::preview_row(
                                ui,
                                item,
                                &name,
                                &mut budget,
                                pending,
                            );
                            for (step, icon, tip) in [
                                (-1, widgets::Icon::Up, "위로 · Move up"),
                                (1, widgets::Icon::Down, "아래로 · Move down"),
                            ] {
                                let target = rank.saturating_add_signed(step);
                                let enabled =
                                    target != rank && target < self.order.len();
                                let button = ui
                                    .add_enabled_ui(enabled, |ui| {
                                        widgets::icon(
                                            ui,
                                            icon,
                                            false,
                                            &format!("{name} · {tip}"),
                                        )
                                    })
                                    .inner;
                                #[cfg(test)]
                                ui.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new((
                                            "pipe-move",
                                            format!("{rank}/{step}"),
                                        )),
                                        button.rect,
                                    )
                                });
                                if button.clicked() {
                                    movement = Some((rank, target));
                                    ui.scroll_to_rect(
                                        rect.translate(vec2(
                                            0.,
                                            step as f32 * 48.,
                                        )),
                                        None,
                                    );
                                }
                            }
                        })
                    });
                }
            });
        if let Some((from, to)) = movement {
            self.order.swap(from, to);
            ui.ctx().request_repaint();
        }
    }

    pub(super) fn ui(
        &mut self,
        ui: &mut Ui,
        items: &mut [Item],
        pending: &mut bool,
        apply: bool,
    ) -> Option<bool> {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(238., 476.));
        ui.spacing_mut().item_spacing = vec2(6., 6.);
        ui.horizontal_wrapped(|ui| {
            ui.strong("GIMP 이미지 파이프");
            ui.weak(format!("GIH · {}개", self.order.len()));
        });
        ui.separator();
        ui.horizontal(|ui| {
            let label = ui.label("이름");
            let _input = ui
                .add_sized(
                    [ui.available_width(), 26.],
                    egui::TextEdit::singleline(&mut self.title)
                        .char_limit(32)
                        .hint_text("묶음 이름"),
                )
                .labelled_by(label.id);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("pipe", "title")), _input.rect)
            });
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("팁 전환");
            for (mode, label, hint) in [
                (Mode::Sequential, "순서", "목록 순으로 반복 · Incremental"),
                (Mode::Random, "무작위", "매번 무작위로 선택 · Random"),
                (
                    Mode::Pressure,
                    "필압",
                    "약한 압력부터 강한 압력 순 · Pressure",
                ),
            ] {
                let _button = ui
                    .selectable_value(&mut self.mode, mode, label)
                    .on_hover_text(hint);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("pipe", label)), _button.rect)
                });
            }
        });
        if !self.valid_name() {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "묶음 이름을 입력하세요.",
            );
        }
        let first = export::gbr_spacing(&items[self.order[0]].preset);
        let mode = match self.mode {
            Mode::Sequential => "목록 순서대로 반복",
            Mode::Random => "무작위로 선택",
            Mode::Pressure => "약한 필압부터 강한 필압 순",
        };
        ui.label(format!("첫 팁 간격 {first}% · {mode}"));
        ui.weak("Parfait에서는 개별 팁으로 불러옵니다.");
        ui.separator();
        let room = (screen.y - ui.min_rect().height() - 108.)
            .clamp(54., 294.)
            .min(self.order.len() as f32 * 48. + 2.);
        self.list(ui, items, pending, room);
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "뒤로", 76.)
                .on_hover_text("선택 유지 · Back · Esc")
                .clicked()
            {
                return Some(false);
            }
            let save = ui
                .add_enabled_ui(self.valid_name(), |ui| {
                    widgets::primary_button(ui, "GIH 저장…", 144.)
                })
                .inner
                .on_hover_text(format!(
                    "Save GIMP image pipe · {}",
                    widgets::dialog_keys::APPLY
                ));
            (self.valid_name() && (save.clicked() || apply)).then_some(true)
        })
        .inner
    }
}

#[test]
fn pipe_rejects_control_characters_and_stale_order_before_writing() {
    let mut items = crate::brushes::defaults()
        .into_iter()
        .filter(|p| matches!(p.brush.tip, BrushTip::Image { .. }))
        .map(|p| {
            let mut item = Item::preset(p, "");
            item.selected = true;
            item
        })
        .collect::<Vec<_>>();
    let mut pipe = Pipe::new(&items);
    let selected = pipe.selected(&items).unwrap();
    let done = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let mut data = Vec::new();
    for bad in [" ", "a\nb", "x\0y"] {
        pipe.title = bad.to_owned();
        assert!(pipe.write(&mut data, &selected, &stop, &done).is_err());
    }
    pipe.title = "봄".into();
    stop.store(true, Ordering::Release);
    assert!(pipe.write(&mut data, &selected, &stop, &done).is_err());
    assert!(data.is_empty());
    stop.store(false, Ordering::Release);
    for (mode, key) in
        [(Mode::Sequential, "incremental"), (Mode::Random, "random")]
    {
        pipe.mode = mode;
        data.clear();
        pipe.write(&mut data, &selected, &stop, &done).unwrap();
        let params = data.split(|&b| b == b'\n').nth(1).unwrap();
        assert!(params.ends_with(format!("sel0:{key}").as_bytes()));
    }
    items[0].selected = false;
    assert!(pipe.selected(&items).is_err());
    items[0].selected = true;
    pipe.order[0] = pipe.order[1];
    assert!(pipe.selected(&items).is_err());
}
