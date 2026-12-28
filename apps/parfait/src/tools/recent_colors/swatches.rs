//! Edits remain local to this window until Save or Use.
mod manager;
use super::{ColorSets, Command, Ink, LIMIT, Parfait, grid, hex_text, tile};
use crate::widgets::{self, Icon};
use eframe::egui::{self, Key, Ui};

pub(crate) struct SwatchDialog {
    history_first: bool,
    draft: ColorSets,
    manager: manager::Manager,
    last_import: Option<Box<manager::LastImport>>,
    export_format: super::exchange::Format,
    source: Option<Ink>,
    selected: Option<usize>,
    use_color: Option<Ink>,
    error: Option<String>,
}

impl Parfait {
    pub(crate) fn swatch_file(path: &std::path::Path) -> bool {
        super::exchange::Format::for_input(path).is_some()
    }

    pub(crate) fn swatch_drop_reason(
        &self,
        ctx: &egui::Context,
    ) -> Option<&'static str> {
        if self.file_opens.waiting()
            || !self.tabs.pending.is_empty()
            || self.tabs.in_flight.is_some()
        {
            return Some("파일 열기가 끝나면 색상표를 놓아 주세요.");
        }
        if self.error.is_none()
            && let Some(dialog) = &self.settings.swatches
        {
            return (!dialog.ready_for_import()
                || egui::Popup::is_any_open(ctx))
            .then_some("세트 이름 편집이나 삭제 확인을 마쳐 주세요.");
        }
        if self.dialog_open() {
            return Some("현재 편집 창을 먼저 닫아 주세요.");
        }
        if self.documents.is_empty() {
            return Some("그림을 연 뒤 색상표를 놓아 주세요.");
        }
        self.command_disabled_reason(Command::ColorSet)
    }

    pub(crate) fn preview_swatch_drop(
        &mut self,
        ctx: &egui::Context,
        path: &std::path::Path,
    ) {
        if crate::file_dialog::input_blocked(ctx) {
            return;
        }
        if let Some(reason) = self.swatch_drop_reason(ctx) {
            self.notice = Some(reason.into());
            return;
        }
        if self.settings.swatches.is_none() {
            self.execute_command(Command::ColorSet, ctx);
        }
        if let Some(dialog) = &mut self.settings.swatches {
            dialog.stage_palette(path);
            ctx.memory_mut(|m| m.stop_text_input());
            ctx.request_repaint();
        }
    }

    pub(crate) fn open_swatches(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        let history_first = command == Command::ColorHistory;
        let current = (self.tools.color_slot < 2).then_some(self.brush.color);
        let recent = self.tools.recent_colors.0.first().copied();
        let draft = self.tools.pinned_colors.clone();
        let selected = (!draft.pins().0.is_empty()).then_some(0);
        let source =
            if history_first { recent.or(current) } else { current.or(recent) };
        self.settings.swatches = Some(SwatchDialog {
            history_first,
            manager: Default::default(),
            last_import: None,
            export_format: Default::default(),
            selected,
            source,
            draft,
            use_color: None,
            error: None,
        });
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            egui::ViewportCommand::Focus,
        );
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    pub(crate) fn swatches_ui(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.settings.swatches.take() else { return };
        let mut open = true;
        let (mut cancel, mut save) = dialog.keys(ctx);
        let mut apply = None;
        let bounds = ctx.content_rect();
        let width = (bounds.width() - 48.).clamp(260., 396.);
        let height = (bounds.height() - 272.).clamp(88., 414.);
        let title = if dialog.history_first {
            "컬러 히스토리"
        } else {
            "컬러 세트"
        };
        egui::Window::new(title)
            .id(egui::Id::new("swatch_editor"))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .default_pos(
                bounds.center() - egui::vec2(width / 2., (height + 70.) / 2.),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                dialog.manager_ui(ui);
                ui.separator();
                let current =
                    (self.tools.color_slot < 2).then_some(self.brush.color);
                let body_height = height
                    - if dialog.has_message() {
                        ui.text_style_height(&egui::TextStyle::Body)
                            + ui.spacing().item_spacing.y
                    } else {
                        0.
                    };
                egui::ScrollArea::vertical()
                    .max_height(body_height.max(60.))
                    .show(ui, |ui| {
                        if dialog.history_first {
                            dialog.source_ui(
                                ui,
                                current,
                                &self.tools.recent_colors.0,
                            );
                            ui.separator();
                            dialog.pinned_ui(ui);
                        } else {
                            dialog.pinned_ui(ui);
                            ui.separator();
                            dialog.source_ui(
                                ui,
                                current,
                                &self.tools.recent_colors.0,
                            );
                        }
                    });
                ui.separator();
                let target = dialog.use_color.or_else(|| {
                    if dialog.history_first {
                        dialog.source
                    } else {
                        dialog
                            .selected
                            .map(|i| dialog.draft.pins().0[i])
                            .or(dialog.source)
                    }
                });
                let name = if self.tools.front_color == 1 {
                    "서브"
                } else {
                    "메인"
                };
                ui.horizontal(|ui| {
                    if let Some([r, g, b]) = target {
                        let (rct, _) = ui.allocate_exact_size(
                            egui::vec2(26., 19.),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            rct,
                            2.,
                            egui::Color32::from_rgb(r, g, b),
                        );
                        ui.label(hex_text([r, g, b]));
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!("→ {name} 컬러"))
                                    .weak(),
                            )
                            .truncate(),
                        );
                    } else {
                        ui.weak("사용할 색상을 선택하세요.");
                    }
                });
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        ui.spacing_mut().interact_size.y = button_height(ui);
                        cancel |=
                            widgets::action_button(ui, "취소", 64.).clicked();
                        save |= ui
                            .add_enabled_ui(dialog.can_apply(), |ui| {
                                widgets::action_button(ui, "저장", 64.)
                            })
                            .inner
                            .on_hover_text("견본만 저장 · Ctrl/Cmd + Enter")
                            .clicked();
                        if ui
                            .add_enabled_ui(
                                target.is_some() && dialog.can_apply(),
                                |ui| {
                                    widgets::primary_button(
                                        ui,
                                        "색상 사용",
                                        108.,
                                    )
                                },
                            )
                            .inner
                            .on_hover_text(
                                "견본을 저장하고 선택한 색상을 사용합니다",
                            )
                            .clicked()
                        {
                            apply = target;
                        }
                    },
                );
            });
        if crate::file_dialog::input_blocked(ctx) {
            self.settings.swatches = Some(dialog);
            return;
        }
        if !open || cancel {
            return;
        }
        if (save || apply.is_some()) && dialog.prepare_save() {
            if self.tools.pinned_colors != dialog.draft {
                let old = std::mem::replace(
                    &mut self.tools.pinned_colors,
                    dialog.draft.clone(),
                );
                self.persist_preferences(true);
                if self.preferences_read_failed
                    || !self
                        .preferences_saved
                        .as_ref()
                        .is_some_and(|s| s.matches(self))
                {
                    self.tools.pinned_colors = old;
                    dialog.error =
                        Some(self.error.take().unwrap_or_else(|| {
                            "기존 설정을 보호하기 위해 저장하지 않았습니다."
                                .into()
                        }));
                    self.settings.swatches = Some(dialog);
                    return;
                }
            }
            if let Some(ink) = apply {
                self.use_ink(ink, false);
            }
            ctx.request_repaint();
        } else {
            self.settings.swatches = Some(dialog);
        }
    }
}

impl SwatchDialog {
    fn source_ui(&mut self, ui: &mut Ui, current: Option<Ink>, recent: &[Ink]) {
        ui.horizontal(|ui| {
            ui.strong("현재 색");
            if let Some(ink) = current {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(32., 26.),
                    egui::Sense::hover(),
                );
                if tile(
                    ui,
                    rect,
                    ink,
                    self.source,
                    ("editor_current", false, 0),
                ) {
                    self.source = Some(ink);
                    self.use_color = Some(ink);
                }
                ui.label(hex_text(ink));
            } else {
                ui.weak("투명색");
            }
        });
        ui.strong("최근 사용 색상");
        if recent.is_empty() {
            ui.weak("그림에 사용한 색이 여기에 표시됩니다.");
        } else if let Some(ink) =
            grid(ui, recent, self.source, "editor_recent", 12)
        {
            self.source = Some(ink);
            self.use_color = Some(ink);
        }
    }

    fn pinned_ui(&mut self, ui: &mut Ui) {
        let pins = &mut self.draft.pins_mut().0;
        ui.strong(format!("고정 견본   {} / {LIMIT}", pins.len()));
        if pins.is_empty() {
            ui.horizontal_wrapped(|ui| {
                let starter = ui.button("기본색 12개 넣기");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("set_starter"), starter.rect)
                });
                if starter.clicked() {
                    pins.extend(super::mixing::STARTERS);
                    self.selected = Some(0);
                    self.use_color = Some(pins[0]);
                    ui.ctx().request_repaint();
                }
                ui.weak("또는 + 로 선택한 색을 추가하세요.");
            });
        } else if let Some(ink) =
            grid(ui, pins, self.selected.map(|i| pins[i]), "editor_pinned", 12)
        {
            self.selected = pins.iter().position(|&c| c == ink);
            self.use_color = Some(ink);
        }
        let addable = self.source.filter(|c| !pins.contains(c));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            let icon = |ui: &mut Ui,
                        kind,
                        label: &'static str,
                        enabled: bool,
                        reason: &str| {
                let response = ui
                    .add_enabled_ui(enabled, |ui| {
                        widgets::icon(ui, kind, false, label)
                    })
                    .inner
                    .on_disabled_hover_text(reason);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("pin_action", label)),
                        (response.rect, response.enabled()),
                    )
                });
                response.clicked()
            };
            let reason = if self.source.is_none() {
                "현재 색 또는 최근 색을 선택하세요."
            } else if addable.is_none() {
                "이미 등록된 색입니다."
            } else if pins.len() == LIMIT {
                "견본이 가득 찼습니다. 교체하거나 삭제하세요."
            } else {
                "교체할 견본을 선택하세요."
            };
            if icon(
                ui,
                Icon::Plus,
                "견본 추가",
                addable.is_some() && pins.len() < LIMIT,
                reason,
            ) && let Some(ink) = addable
            {
                self.selected = Some(pins.len());
                pins.push(ink);
                self.use_color = Some(ink);
            }
            let selected = self.selected;
            if icon(
                ui,
                Icon::Transfer,
                "선택한 견본 교체",
                selected.is_some() && addable.is_some(),
                reason,
            ) && let (Some(i), Some(ink)) = (selected, addable)
            {
                pins[i] = ink;
                self.use_color = Some(ink);
            }
            for (kind, label, step) in [
                (Icon::Up, "앞으로 이동", -1isize),
                (Icon::Down, "뒤로 이동", 1),
            ] {
                let to = selected
                    .and_then(|i| i.checked_add_signed(step))
                    .filter(|&i| i < pins.len());
                if icon(ui, kind, label, to.is_some(), "더 이동할 수 없습니다.")
                    && let (Some(i), Some(to)) = (selected, to)
                {
                    pins.swap(i, to);
                    self.selected = Some(to);
                    self.use_color = Some(pins[to]);
                }
            }
            if icon(
                ui,
                Icon::Trash,
                "견본 삭제",
                selected.is_some(),
                "등록된 견본이 없습니다.",
            ) && let Some(i) = selected
            {
                pins.remove(i);
                self.selected =
                    pins.len().checked_sub(1).map(|last| i.min(last));
                self.use_color = self.selected.map(|j| pins[j]);
            }
            if let Some(ink) = self.source {
                let (r, _) = ui.allocate_exact_size(
                    egui::vec2(24., 20.),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(
                    r,
                    2.,
                    egui::Color32::from_rgb(ink[0], ink[1], ink[2]),
                );
                ui.add(egui::Label::new(hex_text(ink)).truncate());
            }
        });
    }
}

fn button_height(ui: &Ui) -> f32 {
    (ui.text_style_height(&egui::TextStyle::Button)
        + 2. * ui.spacing().button_padding.y)
        .ceil()
        .max(24.)
}
