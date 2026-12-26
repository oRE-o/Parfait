//! Independent horizontal and vertical ranges around one fixed source color.
use super::{ColorGrid, Ink, Ui, egui, hsv_to_rgb, rgb_to_hsv};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Channel {
    Hue,
    Saturation,
    Value,
    Lightness,
    Red,
    Green,
    Blue,
}

impl Channel {
    const ALL: [Self; 7] = [
        Self::Hue,
        Self::Saturation,
        Self::Value,
        Self::Lightness,
        Self::Red,
        Self::Green,
        Self::Blue,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Hue => "색상 H",
            Self::Saturation => "채도 S",
            Self::Value => "명도 V",
            Self::Lightness => "밝기 L",
            Self::Red => "빨강 R",
            Self::Green => "초록 G",
            Self::Blue => "파랑 B",
        }
    }
}

pub(super) fn offset(ink: Ink, axes: [Channel; 2], amounts: [f32; 2]) -> Ink {
    use Channel::*;
    // Always apply hue/saturation/value, then HSL lightness, then RGB.
    // Swapping both axes and distances must give exactly the same result.
    let delta = |channel| {
        if axes[0] == channel {
            amounts[0]
        } else if axes[1] == channel {
            amounts[1]
        } else {
            0.
        }
    };
    let [mut h, mut s, mut v] = rgb_to_hsv(ink);
    h += delta(Hue);
    s = (s + delta(Saturation)).clamp(0., 1.);
    v = (v + delta(Value)).clamp(0., 1.);
    if delta(Lightness) != 0. {
        let light = v * (1. - s * 0.5);
        let chroma = light.min(1. - light);
        let saturation = if chroma > 0. { (v - light) / chroma } else { 0. };
        let light = (light + delta(Lightness)).clamp(0., 1.);
        v = light + saturation * light.min(1. - light);
        s = if v > 0. { 2. * (1. - light / v) } else { 0. };
    }
    let rgb = hsv_to_rgb(h, s, v);
    std::array::from_fn(|i| {
        (f32::from(rgb[i]) + delta([Red, Green, Blue][i]) * 255.)
            .round()
            .clamp(0., 255.) as u8
    })
}

impl ColorGrid {
    pub(super) fn axis_ui(&mut self, ui: &mut Ui, i: usize, name: &str) {
        ui.push_id(i, |ui| {
            ui.horizontal(|ui| {
                ui.label(name);
                let combo = egui::ComboBox::from_id_salt("axis")
                    .width((ui.available_width() - 60.).max(74.))
                    .selected_text(self.axes[i].label())
                    .show_ui(ui, |ui| {
                        for channel in Channel::ALL {
                            let r = ui.selectable_label(
                                channel == self.axes[i],
                                channel.label(),
                            );
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new((
                                        "channel",
                                        i,
                                        channel.label(),
                                    )),
                                    r.rect,
                                )
                            });
                            if r.clicked() {
                                if self.axes[1 - i] == channel {
                                    self.axes.swap(0, 1);
                                } else {
                                    self.axes[i] = channel;
                                }
                            }
                        }
                    });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("axis", i)),
                        combo.response.rect,
                    )
                });
                combo.response.on_hover_text(
                    "다른 축과 같은 항목을 고르면 두 축을 맞바꿉니다.",
                );
                ui.label(format!("±{}%", self.ranges[i]));
            });
            ui.spacing_mut().slider_width = ui.available_width();
            let slider = ui
                .add(
                    egui::Slider::new(&mut self.ranges[i], 1..=100)
                        .show_value(false),
                )
                .on_hover_text("기준색에서 양쪽 끝까지의 변화량");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("axis_range", i)), slider.rect)
            });
            if let Some(f) =
                crate::widgets::track_pointer(ui, slider.id, slider.rect)
            {
                self.ranges[i] = (1. + 99. * f).round() as u8;
            }
        });
    }
}

#[cfg(test)]
#[test]
fn offsets_preserve_center_wrap_hue_and_clamp_rgb_and_lightness() {
    use Channel::*;
    for a in Channel::ALL {
        for b in Channel::ALL {
            if a == b {
                continue;
            }
            for ink in [[0; 3], [255; 3], [161, 4, 78], [38, 181, 219]] {
                assert_eq!(offset(ink, [a, b], [0., 0.]), ink);
                assert_eq!(
                    offset(ink, [a, b], [0.2, -0.1]),
                    offset(ink, [b, a], [-0.1, 0.2])
                );
            }
        }
    }
    assert_eq!(offset([255, 0, 0], [Hue, Value], [-1. / 3., 0.]), [0, 0, 255]);
    assert_eq!(
        offset([255, 0, 0], [Lightness, Blue], [0.25, 0.]),
        [255, 128, 128]
    );
    assert_eq!(offset([62, 98, 120], [Red, Blue], [1., -1.]), [255, 98, 0]);
    assert_eq!(offset([255, 0, 0], [Saturation, Value], [-1., 0.]), [255; 3]);
}
