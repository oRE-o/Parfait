//! Bounded display-scale steps. Percentages use hundredths internally so editing,
//! ordering and duplicate detection do not depend on float rounding artifacts.
use eframe::egui;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq,
};

const LIMIT: usize = 32;
const MIN: u32 = 78;
const MAX: u32 = 320_000;
const DEFAULTS: &[u32] = &[
    78, 156, 313, 625, 1250, 2500, 3330, 5000, 6670, 10000, 15000, 20000,
    40000, 80000, 160000, 320000,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomLevels {
    values: [u32; LIMIT],
    len: u8,
}
impl Default for ZoomLevels {
    fn default() -> Self {
        let mut values = [0; LIMIT];
        values[..DEFAULTS.len()].copy_from_slice(DEFAULTS);
        Self { values, len: DEFAULTS.len() as u8 }
    }
}
impl Serialize for ZoomLevels {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for value in &self.values[..self.len()] {
            seq.serialize_element(&(f64::from(*value) / 100.))?;
        }
        seq.end()
    }
}
impl<'de> Deserialize<'de> for ZoomLevels {
    fn deserialize<D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        struct Values;
        impl<'de> serde::de::Visitor<'de> for Values {
            type Value = ZoomLevels;
            fn expecting(
                &self,
                f: &mut std::fmt::Formatter,
            ) -> std::fmt::Result {
                f.write_str("2–32 strictly increasing display percentages between 0.78 and 3200")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                use serde::de::Error;
                let mut out = ZoomLevels { values: [0; LIMIT], len: 0 };
                while let Some(value) = seq.next_element::<f64>()? {
                    if out.len() >= LIMIT
                        || !value.is_finite()
                        || !(0.78..=3200.).contains(&value)
                    {
                        return Err(A::Error::custom(
                            "Invalid display scale list",
                        ));
                    }
                    out.values[out.len()] = (value * 100.).round() as u32;
                    out.len += 1;
                }
                if !out.validate() {
                    return Err(A::Error::custom(
                        "Display scales must be sorted, unique and contain at least two steps",
                    ));
                }
                Ok(out)
            }
        }
        deserializer.deserialize_seq(Values)
    }
}
impl ZoomLevels {
    fn len(&self) -> usize {
        usize::from(self.len)
    }
    pub fn validate(&self) -> bool {
        (2..=LIMIT).contains(&self.len())
            && self.values[..self.len()].iter().all(|v| (MIN..=MAX).contains(v))
            && self.values[..self.len()].windows(2).all(|p| p[0] < p[1])
            && self.values[self.len()..].iter().all(|v| *v == 0)
    }
    fn percent(&self, index: usize) -> f32 {
        self.values[index] as f32 / 100.
    }
    pub(crate) fn percentages(&self) -> impl Iterator<Item = f32> + '_ {
        (0..self.len()).map(|index| self.percent(index))
    }
    fn units(value: f32) -> Result<u32, &'static str> {
        if !value.is_finite()
            || !crate::canvas::View::percent_range().contains(&value)
        {
            return Err("배율은 0.78~3200%로 입력해 주세요.");
        }
        Ok((value * 100.).round() as u32)
    }
    fn insert(&mut self, percent: f32) -> Result<usize, &'static str> {
        let value = Self::units(percent)?;
        if self.len() >= LIMIT {
            return Err("배율 단계는 최대 32개입니다.");
        }
        let index = self.values[..self.len()].partition_point(|v| *v < value);
        if index < self.len() && self.values[index] == value {
            return Err("이미 등록된 배율입니다.");
        }
        let len = self.len();
        self.values.copy_within(index..len, index + 1);
        self.values[index] = value;
        self.len += 1;
        Ok(index)
    }
    fn remove(&mut self, index: usize) -> Result<(), &'static str> {
        if self.len() <= 2 {
            return Err("배율 단계는 최소 2개를 유지해 주세요.");
        }
        if index >= self.len() {
            return Err("변경할 배율을 먼저 선택해 주세요.");
        }
        let len = self.len();
        self.values.copy_within(index + 1..len, index);
        self.values[len - 1] = 0;
        self.len -= 1;
        Ok(())
    }
    fn change(
        &mut self,
        index: usize,
        percent: f32,
    ) -> Result<usize, &'static str> {
        if index >= self.len() {
            return Err("변경할 배율을 먼저 선택해 주세요.");
        }
        let value = Self::units(percent)?;
        if self.values[index] == value {
            return Ok(index);
        }
        if self.values[..self.len()].contains(&value) {
            return Err("이미 등록된 배율입니다.");
        }
        // Two-entry lists may still change either endpoint; commit atomically.
        let mut next = *self;
        let len = next.len();
        next.values.copy_within(index + 1..len, index);
        next.values[len - 1] = 0;
        next.len -= 1;
        let selected = next.insert(percent)?;
        *self = next;
        Ok(selected)
    }
    /// Nearest configured step in the requested direction, with bounded large
    /// deltas. Manual scales outside the list never jump the opposite way.
    pub fn step(&self, zoom: f32, delta: i32) -> Option<f32> {
        if !zoom.is_finite() || zoom <= 0. {
            return None;
        }
        if delta == 0 {
            return Some(zoom);
        }
        let value = zoom * 10_000.;
        let epsilon = value.abs().max(1.) * 4. * f32::EPSILON;
        let values = &self.values[..self.len()];
        let index = if delta > 0 {
            let start =
                values.iter().position(|v| *v as f32 > value + epsilon)?;
            start.saturating_add(delta as usize - 1).min(self.len() - 1)
        } else {
            let start =
                values.iter().rposition(|v| (*v as f32) < value - epsilon)?;
            start.saturating_sub(delta.unsigned_abs() as usize - 1)
        };
        Some(self.values[index] as f32 / 10_000.)
    }
}

pub(crate) struct Editor {
    selected: Option<usize>,
    input: f32,
    error: Option<&'static str>,
    reveal: bool,
}
impl Default for Editor {
    fn default() -> Self {
        Self { selected: None, input: 100., error: None, reveal: false }
    }
}
impl Editor {
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui, levels: &mut ZoomLevels) {
        self.selected = self.selected.filter(|i| *i < levels.len());
        let width = ui.available_width();
        let list_width = (width * 0.35).clamp(80., 108.);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(list_width);
                let mut revealing = None;
                let list = egui::ScrollArea::vertical()
                    .id_salt("display_scale_list")
                    .max_width(list_width)
                    .max_height(118.)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.;
                        for index in 0..levels.len() {
                            let value = levels.percent(index);
                            let response = ui.selectable_label(
                                self.selected == Some(index),
                                format!("{value}%"),
                            );
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("zoom_level", index)),
                                    response.rect,
                                )
                            });
                            if response.clicked() {
                                self.selected = Some(index);
                                self.input = value;
                                self.error = None;
                            }
                            if self.reveal && self.selected == Some(index) {
                                response
                                    .scroll_to_me(Some(egui::Align::Center));
                                revealing = Some(response.rect);
                            }
                        }
                    });
                // Keep the request through layout/discard passes until the
                // selected row has actually entered the list viewport.
                if revealing
                    .is_some_and(|rect| list.inner_rect.contains(rect.center()))
                {
                    self.reveal = false;
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("zoom_level_viewport"),
                        list.inner_rect,
                    )
                });
                let _ = list;
            });
            ui.vertical(|ui| {
                ui.set_width(
                    (width - list_width - ui.spacing().item_spacing.x).max(1.),
                );
                ui.horizontal(|ui| {
                    ui.label("배율");
                    let response = ui.add(
                        egui::DragValue::new(&mut self.input)
                            .range(crate::canvas::View::percent_range())
                            .max_decimals(2)
                            .speed(1.)
                            .suffix("%"),
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new("zoom_level_input"),
                            response.rect,
                        )
                    });
                    if response.changed() {
                        self.error = None;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for (label, enabled) in [
                        ("추가", levels.len() < LIMIT),
                        ("변경", self.selected.is_some()),
                        ("삭제", self.selected.is_some() && levels.len() > 2),
                    ] {
                        let response =
                            ui.add_enabled(enabled, egui::Button::new(label));
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("zoom_level_action", label)),
                                response.rect,
                            )
                        });
                        if response.clicked() {
                            let result = match label {
                                "추가" => levels.insert(self.input),
                                "변경" => levels
                                    .change(self.selected.unwrap(), self.input),
                                _ => levels.remove(self.selected.unwrap()).map(
                                    |()| {
                                        self.selected
                                            .unwrap()
                                            .min(levels.len() - 1)
                                    },
                                ),
                            };
                            match result {
                                Ok(index) => {
                                    self.selected = Some(index);
                                    self.input = levels.percent(index);
                                    self.error = None;
                                    self.reveal = true;
                                }
                                Err(message) => self.error = Some(message),
                            }
                        }
                    }
                });
                let reset = ui.button("배율 기본값 복원");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("zoom_level_reset"), reset.rect)
                });
                if reset.clicked() {
                    *levels = Default::default();
                    *self = Default::default();
                }
                ui.small("2~32단계 · 소수 둘째 자리까지");
                if let Some(message) = self.error {
                    ui.colored_label(egui::Color32::LIGHT_RED, message);
                }
            });
        });
        ui.small("메뉴·확대/축소 버튼·줌 도구 클릭에 적용합니다.\n휠·핀치·드래그·배율 직접 입력은 연속 배율을 사용합니다.");
    }
}

#[cfg(test)]
mod tests;
