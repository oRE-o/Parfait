//! Keep all crop arithmetic in source pixels. The preview only transforms
//! these rectangles to screen space, including the first and last pixel.
use super::{Result, Ui, egui, ensure, formats, widgets};
use anyhow::Context;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::brushes::tips) struct Insets {
    pub start: [u32; 2],
    pub end: [u32; 2],
    pub gap: [u32; 2],
}

pub(super) struct Layout {
    pub(super) cell: [u32; 2],
    start: [u32; 2],
    stride: [u32; 2],
    columns: u32,
    pub(super) count: u32,
}

impl Layout {
    pub(super) fn origin(&self, n: u32) -> [u32; 2] {
        debug_assert!(n < self.count);
        [
            self.start[0] + n % self.columns * self.stride[0],
            self.start[1] + n / self.columns * self.stride[1],
        ]
    }
}

impl Insets {
    pub(super) fn layout(
        &self,
        size: [u32; 2],
        grid: [u32; 2],
    ) -> Result<Layout> {
        let count = grid[0].saturating_mul(grid[1]);
        ensure!(
            (2..=formats::MAX_TIPS as u32).contains(&count),
            "전체 칸 수를 2~128개로 맞춰 주세요."
        );
        let mut cell = [0; 2];
        let mut stride = [0; 2];
        for (axis, label) in ["가로", "세로"].into_iter().enumerate() {
            let cells = grid[axis];
            let gap = if cells > 1 { self.gap[axis] } else { 0 };
            let space = size[axis]
                .checked_sub(self.start[axis])
                .and_then(|v| v.checked_sub(self.end[axis]))
                .and_then(|v| v.checked_sub(gap.saturating_mul(cells - 1)))
                .filter(|&v| v >= cells)
                .with_context(|| {
                    format!("{label} 여백이나 칸 간격을 줄여 주세요.")
                })?;
            let extra = space % cells;
            ensure!(
                extra == 0,
                "{label} {space}px을 {cells}칸으로 나누면 {extra}px이 남습니다. 여백을 조절하세요."
            );
            cell[axis] = space / cells;
            stride[axis] = cell[axis] + gap;
        }
        Ok(Layout { cell, start: self.start, stride, columns: grid[0], count })
    }

    pub(super) fn controls(
        &mut self,
        ui: &mut Ui,
        size: [u32; 2],
        grid: [u32; 2],
    ) {
        let field_width =
            ((ui.available_width() - 3. * ui.spacing().item_spacing.x) / 4.)
                .min(110.);
        for (axis, labels) in
            [["왼쪽", "오른쪽", "열 간격"], ["위", "아래", "행 간격"]]
                .into_iter()
                .enumerate()
        {
            ui.horizontal(|ui| {
                for (i, value) in [
                    &mut self.start[axis],
                    &mut self.end[axis],
                    &mut self.gap[axis],
                ]
                .into_iter()
                .enumerate()
                {
                    let enabled = i != 2 || grid[axis] > 1;
                    let label = labels[i];
                    ui.vertical(|ui| {
                        ui.set_width(field_width);
                        ui.spacing_mut().item_spacing.y = 2.;
                        let field = ui
                            .add(egui::Label::new(label).truncate())
                            .on_hover_text(label);
                        let control = egui::DragValue::new(value)
                            .range(0..=size[axis].saturating_sub(1))
                            .speed(0.25);
                        ui.add_enabled_ui(enabled, |ui| {
                            ui.add_sized([field_width, 25.], control)
                                .labelled_by(field.id)
                                .on_hover_text(format!("{label} · px"))
                                .on_disabled_hover_text(
                                    "두 칸 이상일 때 사용합니다.",
                                );
                        });
                    });
                }
                if axis == 0 {
                    self.reset(ui);
                } else {
                    ui.weak("px");
                }
            });
        }
    }

    fn reset(&mut self, ui: &mut Ui) {
        let button = widgets::icon(
            ui,
            widgets::Icon::Undo,
            false,
            "여백과 칸 간격을 0px로 초기화 · Reset margins and gaps",
        );
        if button.clicked() {
            *self = Self::default();
        }
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("sheet", "reset")), button.rect)
        });
    }
}

#[test]
fn unequal_borders_and_gaps_share_checked_pixel_coordinates() {
    let insets = Insets { start: [5, 4], end: [7, 1], gap: [2, 3] };
    let layout = insets.layout([31, 22], [3, 2]).unwrap();
    assert_eq!(layout.cell, [5, 7]);
    assert_eq!(layout.origin(0), [5, 4]);
    assert_eq!(layout.origin(1), [12, 4]);
    assert_eq!(layout.origin(3), [5, 14]);
    assert_eq!(layout.origin(5), [19, 14]);
    assert!(insets.layout([30, 22], [3, 2]).is_err());
    assert!(insets.layout([16, 22], [3, 2]).is_err());
    assert!(insets.layout([31, 6], [3, 2]).is_err());
    let extreme = Insets { gap: [u32::MAX, 0], ..Default::default() };
    assert!(extreme.layout([31, 22], [3, 2]).is_err());
    assert_eq!(extreme.layout([31, 22], [1, 2]).unwrap().cell, [31, 11]);
    assert!(insets.layout([31, 22], [0, 3]).is_err());
}
