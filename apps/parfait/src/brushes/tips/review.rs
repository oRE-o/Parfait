use super::{Item, Review, Source, ToolCategory, egui, pack::Output, widgets};

#[derive(Default)]
enum TileAction {
    #[default]
    None,
    Edit,
    Only,
}

impl Item {
    fn tile(
        &mut self,
        ui: &mut egui::Ui,
        cell: egui::Vec2,
        available: bool,
        strokes: bool,
        list: bool,
        mixed: bool,
        packing: bool,
        stroke_budget: &mut usize,
        cursor: bool,
        reveal: bool,
    ) -> TileAction {
        let (id, rect) = ui.allocate_space(cell);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let preview_width = if strokes {
            (rect.width() * 0.34).clamp(68., 222.)
        } else {
            cell.y - 8.
        };
        let (area, footer) = if list {
            let area = rect
                .with_min_x(rect.left() + 24.)
                .with_max_x(rect.left() + 24. + preview_width);
            (area, rect.with_min_x(area.right() + 4.).shrink(2.))
        } else {
            let area = rect.with_max_y(rect.bottom() - font.size - 13.);
            (area, rect.with_min_y(area.bottom()).shrink(2.))
        };
        let pen = egui::Rect::from_center_size(
            footer.right_center() - egui::vec2(12., 0.),
            egui::vec2(24., footer.height().min(32.)),
        );
        let response = ui.interact(rect, id, egui::Sense::click());
        let name = &self.preset.name;
        let [w, h] = self.original;
        let size = if w == 0 {
            format!("{:.1} px", self.preset.brush.size)
        } else {
            format!("{w} × {h} px")
        };
        let mut label = format!(
            "{name} · {size}\n{} · {} · 간격 {:.1}%",
            if let Some(bundle) = &self.bundle {
                format!("{bundle} · {}", self.filename)
            } else {
                self.filename.clone()
            },
            self.source.label(),
            self.preset.brush.spacing * 100.
        );
        if w > 0 {
            label.push_str(&format!(
                "\n브러시 크기 · {:.2} px",
                self.preset.brush.size
            ));
        }
        if matches!(self.source, Source::Psd | Source::Painting(_)) {
            label.push_str("\n저장된 통합 이미지 · 레이어와 저장 선택 제외\nStored composite only · No layers or saved selections");
        }
        if let Some(info) = &self.source_info {
            label.push_str(&format!("\n{info}"));
            if self.source == Source::Gih {
                label.push_str(
                    "\n개별 팁으로 가져오기 · Switching not imported",
                );
            } else if self.source == Source::Vbr {
                label.push_str("\nApproximate mask · Parfait dynamics");
            }
        }
        if matches!(self.source, Source::Netpbm(_)) {
            label
                .push_str("\nNetpbm · 8비트 마스크 · Single image, 8-bit mask");
        }
        if self.source == Source::Pat {
            label.push_str("\nGIMP 패턴 한 칸 · 반복과 원본 색상 제외\nSingle tile as brush tip · No tiling or source colors");
        }
        if let Some(other) = &self.duplicate {
            label.push_str(&format!("\n같은 모양 · {other}\n설정은 다를 수 있습니다. · Same tip, settings may differ."));
        }
        if let Some(values) = &self.initial {
            label.push_str(&format!(
                "\n처음 이름 · {} · 크기 {:.1} px · 간격 {:.1}%",
                values.name,
                values.size,
                self.original_spacing() * 100.
            ));
        }
        label.push_str("\n우클릭 · 이 항목만 선택 · Select only this tip · F8");
        let active = self.selected || available;
        if active
            && response.clicked()
            && (packing
                || !response
                    .interact_pointer_pos()
                    .is_some_and(|p| pen.contains(p)))
        {
            self.selected = !self.selected;
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Checkbox,
                active,
                self.selected,
                label.clone(),
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("brush-tip", name)), rect)
        });
        if reveal {
            response.scroll_to_me(None);
        }
        if !ui.is_rect_visible(rect) {
            return TileAction::None;
        }
        let mut action = TileAction::None;
        response.context_menu(|ui| {
            if widgets::menu_item(ui, "이 항목만 선택", "F8")
                .on_hover_text("숨긴 선택도 해제합니다. Shift+F8로 복원 · Restore previous checks")
                .clicked() {
                action = TileAction::Only;
                ui.close();
            }
            if !packing && widgets::menu_item(ui, "이름·크기·간격", "F2").clicked() {
                action = TileAction::Edit;
                ui.close();
            }
        });
        let edit = (!packing).then(|| {
            let button =
                ui.interact(pen, id.with("edit"), egui::Sense::click());
            let hint = format!(
                "{name} · 이름·크기·간격 편집 · Edit name, size and spacing · F2"
            );
            button.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &hint)
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("tip-edit", name)), pen)
            });
            button.on_hover_text(hint)
        });
        let hovered = cursor || response.hovered() || response.has_focus();
        response.on_hover_text(if active {
            label
        } else {
            format!("{label}\n다른 항목을 해제하거나 우클릭하세요. · Deselect or right-click to isolate.")
        });
        let style = ui.visuals();
        let bg = style.extreme_bg_color;
        let accent = style.selection.stroke.color;
        let edge = if cursor {
            egui::Stroke::new(2., style.text_color())
        } else if self.selected || hovered {
            egui::Stroke::new(if self.selected { 2. } else { 1. }, accent)
        } else {
            style.widgets.noninteractive.bg_stroke
        };
        let rounding = if crate::theme::classic_defaults(ui) { 0. } else { 5. };
        ui.painter().rect(rect, rounding, bg, edge, egui::StrokeKind::Inside);
        ui.painter().rect_filled(
            footer,
            rounding,
            if self.selected {
                style.selection.bg_fill
            } else if hovered {
                style.widgets.hovered.weak_bg_fill
            } else {
                style.faint_bg_color
            },
        );
        let brush = &self.preset.brush;
        // A wide comparison row shows the source tip beside its stroke.
        // Both views reuse the same two textures, including procedural tips.
        let compare = list && strokes && area.width() >= 142.;
        let color =
            if active { style.text_color() } else { style.weak_text_color() };
        let draw = |texture: &egui::TextureHandle, area: egui::Rect| {
            let original = texture.size_vec2();
            let size = original
                * ((area.width() - 12.) / original.x)
                    .min((area.height() - 16.) / original.y);
            ui.painter().image(
                texture.id(),
                egui::Rect::from_center_size(area.center(), size),
                egui::Rect::from_min_max(
                    egui::pos2(0., 0.),
                    egui::pos2(1., 1.),
                ),
                color,
            );
        };
        let mut sample = area;
        if !strokes || compare {
            let tip = self.texture.get_or_insert_with(|| {
                ui.ctx().load_texture(
                    name.as_str(),
                    super::super::library_tip_image(brush),
                    egui::TextureOptions::LINEAR,
                )
            });
            if compare {
                let divider = area.left() + 46.;
                draw(tip, area.with_max_x(divider));
                ui.painter().vline(
                    divider,
                    area.shrink(12.).y_range(),
                    style.widgets.noninteractive.bg_stroke,
                );
                sample.min.x = divider;
            } else {
                draw(tip, area);
            }
        }
        if strokes {
            if self.stroke.is_none() && *stroke_budget > 0 {
                *stroke_budget -= 1;
                self.stroke = Some(ui.ctx().load_texture(
                    name.as_str(),
                    super::super::library_preview_image(brush),
                    egui::TextureOptions::LINEAR,
                ));
            }
            if let Some(texture) = &self.stroke {
                draw(texture, sample);
            }
        }
        if mixed && !list {
            let tag = self.source.label();
            let label = ui.painter().layout_no_wrap(
                tag.to_owned(),
                egui::FontId::proportional((font.size * 0.7).clamp(11., 16.)),
                style.text_color(),
            );
            let pos = rect.right_top() + egui::vec2(-label.size().x - 7., 4.);
            ui.painter().rect_filled(
                egui::Rect::from_min_size(pos, label.size()).expand(2.),
                2.,
                bg,
            );
            ui.painter().galley(pos, label, color);
        }
        let mark = egui::Rect::from_min_size(
            rect.min + egui::vec2(6., 6.),
            egui::Vec2::splat(14.),
        );
        ui.painter().rect(
            mark,
            3.,
            if self.selected { accent } else { bg },
            egui::Stroke::new(1., if self.selected { accent } else { color }),
            egui::StrokeKind::Inside,
        );
        if self.selected {
            ui.painter().add(egui::Shape::line(
                vec![
                    mark.min + egui::vec2(3., 7.),
                    mark.min + egui::vec2(6., 10.),
                    mark.min + egui::vec2(11., 4.),
                ],
                egui::Stroke::new(1.8, bg),
            ));
        }
        if self.duplicate.is_some() {
            let slot = egui::Rect::from_min_size(
                mark.left_bottom() + egui::vec2(-2., 3.),
                egui::Vec2::splat(18.),
            );
            ui.painter().rect_filled(slot, 3., bg);
            widgets::paint_flat_icon(ui, slot, widgets::Icon::Copy, false, 18.);
        }
        let footer = if let Some(button) = &edit {
            let hot = button.has_focus() || button.hovered();
            if hot {
                ui.painter().rect_stroke(
                    pen,
                    3.,
                    style.selection.stroke,
                    egui::StrokeKind::Inside,
                );
            }
            widgets::paint_flat_icon(ui, pen, widgets::Icon::Rename, hot, 18.);
            footer.with_max_x(pen.left())
        } else {
            footer
        };
        let available = (footer.width() - if list { 14. } else { 6. }).max(1.);
        let name =
            if packing { super::super::finder::names(name).0 } else { name };
        let text = super::super::fit_brush_name(
            ui,
            name,
            available,
            font.clone(),
            color,
        );
        let painter = ui.painter_at(footer);
        if list {
            let small =
                egui::FontId::proportional((font.size * 0.8).clamp(12., 16.));
            let shade =
                if self.selected { color } else { style.weak_text_color() };
            let source = self.source.label();
            let spacing = brush.spacing * 100.;
            let meta = [
                format!(
                    "{source}   ·   {:.1} px   ·   간격 {spacing:.1}%",
                    brush.size
                ),
                format!("{source}  ·  {:.1} px  ·  {spacing:.1}%", brush.size),
                format!("{source}  ·  {spacing:.1}%"),
            ]
            .into_iter()
            .map(|s| painter.layout_no_wrap(s, small.clone(), shade))
            .find(|g| g.size().x <= available)
            .unwrap_or_else(|| {
                super::super::fit_brush_name(
                    ui, source, available, small, shade,
                )
            });
            let x = footer.left() + 7.;
            let y =
                footer.center().y - (text.size().y + meta.size().y + 2.) * 0.5;
            let line = y + text.size().y + 2.;
            painter.galley(egui::pos2(x, y), text, color);
            painter.galley(egui::pos2(x, line), meta, shade);
        } else {
            painter.galley(footer.center() - text.size() / 2., text, color);
        }
        if edit.is_some_and(|button| button.clicked()) {
            TileAction::Edit
        } else {
            action
        }
    }
}

impl Review {
    // Keep one checkpoint across successive solo previews. File additions
    // append to the end, so restoring only touches previously known indices.
    pub(super) fn select_only(&mut self, index: usize) {
        if self
            .items
            .iter()
            .enumerate()
            .all(|(i, item)| item.selected == (i == index))
        {
            return;
        }
        self.remember_checks();
        for (i, item) in self.items.iter_mut().enumerate() {
            item.selected = i == index;
        }
        self.converted = None;
        self.filter.refocus();
        self.filter.reveal_after_edit(index);
    }

    fn restore_selection(&mut self) {
        if let Some(previous) = self.previous_selection.take() {
            for (item, checked) in self.items.iter_mut().zip(previous) {
                item.selected = checked;
            }
            self.converted = None;
            self.filter.refocus();
        }
    }

    pub(super) fn ui(
        &mut self,
        ui: &mut egui::Ui,
        free: usize,
        can_copy: bool,
        guide: &mut Option<super::guide::Guide>,
    ) -> Option<bool> {
        let screen = ui.ctx().content_rect().size();
        let large = ui.text_style_height(&egui::TextStyle::Body) > 20.;
        ui.set_width(
            (screen.x - 48.).clamp(240., if large { 724. } else { 628. }),
        );
        ui.spacing_mut().item_spacing = egui::vec2(6., 6.);
        let compact = screen.y < 520. || (large && screen.y < 640.);
        let packing = self.pack.is_some();
        let library = self.library_export();
        let converting = self.converting();
        let capacity = if packing { self.items.len().min(64) } else { free };
        let mut slots =
            if self.pack.is_some_and(Output::single) { 1 } else { capacity };
        let mut restore_sheet = false;
        let mut pause = false;
        let has_images = self.items.iter().any(|i| i.masks.is_some());
        let bundled =
            self.items.iter().any(|i| i.bundle.is_some() && !i.in_zip);
        let mixed =
            self.items.iter().any(|item| item.source != self.items[0].source);
        let switch = !self.filter.composing(ui)
            && !egui::Popup::is_any_open(ui.ctx())
            && super::filter::pressed(ui, egui::Key::F9, false);
        let mut next_view =
            if switch { !self.list_view } else { self.list_view };
        ui.horizontal_wrapped(|ui| {
            let heading = egui::TextStyle::Body
                .resolve(ui.style())
                .size
                .clamp(17., if screen.x < 500. { 19. } else { 24. });
            ui.label(
                egui::RichText::new(if converting {
                    "브러시 변환"
                } else if packing {
                    "브러시 묶음 내보내기"
                } else {
                    "브러시 가져오기"
                })
                .strong()
                .size(heading),
            );
            for (list, kind, hint) in [
                (false, widgets::Icon::Grid, "격자 보기 · Grid · F9"),
                (
                    true,
                    widgets::Icon::QuickMenu,
                    "목록 보기 · 크기와 간격 비교 · List · F9",
                ),
            ] {
                let response =
                    widgets::icon(ui, kind, self.list_view == list, hint);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new((
                            "tip-view",
                            if list { "list" } else { "grid" },
                        )),
                        response.rect,
                    )
                });
                if response.clicked() && !self.filter.composing(ui) {
                    next_view = list;
                }
            }
            if !library && super::guide::button(ui, self.filter.composing(ui)) {
                *guide = Some(Default::default());
                ui.ctx().request_repaint();
            }
            if guide.is_none() && self.append_controls(ui) {
                pause = true;
                return;
            }
            let first = &self.items[0];
            if let Some(sheet) = &mut self.sheet {
                if widgets::labeled_action(
                    ui,
                    widgets::Icon::Grid,
                    "격자 분할…",
                    "브러시 시트 나누기 · Split brush sheet",
                    false,
                    true,
                )
                .clicked()
                {
                    sheet.begin();
                    ui.ctx().request_repaint();
                }
            } else if self.original_sheet.is_some() {
                let back = widgets::labeled_action(
                    ui,
                    widgets::Icon::Undo,
                    "원본으로…",
                    "분할 전 목록으로 · Return to original sheet",
                    false,
                    true,
                );
                egui::Popup::menu(&back).show(|ui| {
                    ui.set_max_width(250.);
                    ui.label(
                        "분할한 팁의 선택과 편집을 버리고 원본으로 돌아갈까요?",
                    );
                    if widgets::action_button(ui, "원본으로 복원", 170.)
                        .clicked()
                    {
                        restore_sheet = true;
                        ui.close();
                    }
                    if widgets::action_button(ui, "계속 검토", 170.).clicked()
                    {
                        ui.close();
                    }
                });
            }
            if self.pack.is_some_and(Output::single) {
                ui.weak("단일 파일");
            } else if self.pack == Some(super::pack::Output::Sheet) {
                ui.weak("PNG");
            } else if self.pack == Some(super::pack::Output::Pipe) {
                ui.weak("GIH");
            } else if packing || (first.in_zip && self.files == 1) {
                ui.weak("ZIP");
            } else if bundled && self.files == 1 {
                ui.weak("Krita · BUNDLE");
            } else if !mixed {
                ui.weak(first.source.label());
            }
        });
        if pause {
            return None;
        }
        let view_changed = self.list_view != next_view;
        if view_changed {
            self.list_view = next_view;
            self.filter.keep_position(&self.items);
            ui.ctx().request_repaint();
        }
        let first = &self.items[0];
        if restore_sheet && let Some(original) = self.original_sheet.take() {
            *self = *original;
            ui.ctx().request_repaint();
            return None;
        }
        if guide.is_some() || self.sheet.as_ref().is_some_and(|s| s.open) {
            return None;
        }
        let summary = if converting {
            if let Some(saved) = &self.converted {
                saved.clone()
            } else if free == 0 {
                "보관함 가득 참 · 새 파일로만 저장".to_owned()
            } else {
                "보관함에 추가하지 않고 새 파일로 저장".to_owned()
            }
        } else if packing {
            "저장된 프리셋 · 현재 편집과 즐겨찾기 제외".to_owned()
        } else if self.files == 1 {
            first.bundle.clone().unwrap_or_else(|| first.filename.clone())
        } else {
            format!("파일 {}개", self.files)
        };
        ui.horizontal_wrapped(|ui| {
            let count = format!(
                "{} {}개",
                if library { "프리셋" } else { "브러시" },
                self.items.len()
            );
            let size =
                egui::TextStyle::Body.resolve(ui.style()).size.clamp(13., 18.);
            ui.label(
                egui::RichText::new(count)
                    .color(ui.visuals().selection.stroke.color)
                    .size(size),
            );
            if !self.warnings.is_empty() {
                let text = egui::RichText::new(format!(
                    "주의 {}건",
                    self.warnings.len()
                ))
                .color(ui.visuals().warn_fg_color);
                let details = ui
                    .selectable_label(self.details, text)
                    .on_hover_text("제외한 항목과 이유 보기 · Import issues");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("tip-filter", "issues")),
                        details.rect,
                    )
                });
                if details.clicked() {
                    self.details = !self.details;
                }
            }
            if self.repeats > 0 {
                let (rect, _) = ui.allocate_exact_size(
                    egui::Vec2::splat(18.),
                    egui::Sense::hover(),
                );
                widgets::paint_flat_icon(
                    ui,
                    rect,
                    widgets::Icon::Copy,
                    false,
                    18.,
                );
                ui.label(format!("같은 모양 {}개", self.repeats))
                    .on_hover_text(concat!(
                        "저장된 팁 또는 앞선 항목과 픽셀이 같습니다.\n",
                        "설정은 다를 수 있습니다. · Matching tip pixels",
                    ));
            }
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&summary).size(size).weak(),
                )
                .truncate(),
            )
            .on_hover_text(&summary);
        });
        if self.details {
            let back = !egui::Popup::is_any_open(ui.ctx())
                && ui.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                });
            if back {
                self.details = false;
                ui.ctx().request_repaint();
            }
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("tip-errors")
                .max_height((screen.y - 250.).clamp(75., 320.))
                .show(ui, |ui| {
                    for warning in &self.warnings {
                        ui.add(egui::Label::new(warning).wrap());
                        ui.separator();
                    }
                });
            ui.horizontal_wrapped(|ui| {
                if widgets::action_button(ui, "목록으로", 116.).clicked() {
                    self.details = false;
                }
                let label =
                    if self.copied { "복사됨" } else { "내역 복사" };
                let copy = ui
                    .add_enabled_ui(can_copy, |ui| {
                        widgets::action_button(ui, label, 116.)
                    })
                    .inner
                    .on_hover_text(
                        "파일 이름과 제외 이유 복사 · Copy import issues",
                    )
                    .on_disabled_hover_text(
                        "개인정보 설정에서 클립보드 쓰기를 허용하세요.",
                    );
                if can_copy && copy.clicked() {
                    ui.ctx().copy_text(self.warnings.join("\n\n"));
                    self.copied = true;
                }
            });
            return None;
        }
        let mut info = if let Some(format) = self.pack {
            format.hint().to_owned()
        } else if let Some(original) = &self.original_sheet {
            let [columns, rows] = original.sheet.as_ref().unwrap().grid;
            format!("{columns}열 × {rows}행 · 원본의 칸 번호 순서 · 빈 칸 제외")
        } else if mixed {
            let mut notes = vec![];
            for (source, note) in [
                (Source::Apng, "APNG 프레임별 분리"),
                (Source::Abr, "ABR 모양만"),
                (Source::Psd, "PSD 통합 이미지만"),
                (
                    Source::Painting(crate::image_import::Painting::OpenRaster),
                    "ORA 통합 이미지만",
                ),
                (
                    Source::Painting(crate::image_import::Painting::Krita),
                    "KRA 통합 이미지만",
                ),
                (Source::Vbr, "VBR 고정 마스크 근사"),
                (Source::Gih, "GIH 낱개로 분리"),
                (Source::Pat, "GIMP PAT 한 칸만"),
                (Source::Gbr, "GBR 모양과 간격"),
                (Source::Image, "이미지별 알파·명암 선택"),
                (Source::Preset, "PBRUSH 설정 유지"),
            ] {
                if self.items.iter().any(|item| item.source == source) {
                    notes.push(note);
                }
            }
            if self
                .items
                .iter()
                .any(|item| matches!(item.source, Source::Netpbm(_)))
            {
                notes.push("Netpbm 8비트 마스크");
            }
            notes.join(" · ")
        } else {
            match first.source {
                Source::Zip | Source::Canvas | Source::Bundle => unreachable!(),
                Source::Apng => "합성한 프레임을 개별 팁으로 가져옵니다. 재생 시간과 반복은 제외됩니다.".into(),
                Source::Abr => concat!(
                    "모양만 가져옵니다. 필압·간격은 ",
                    "기본값을 쓰며 질감은 제외됩니다."
                )
                .into(),
                Source::Vbr if self.items.len() == 1 => format!(
                    "고정 마스크로 근사 · 크기 {:.1} px · 간격 {:.1}%",
                    first.preset.brush.size, first.preset.brush.spacing * 100.
                ),
                Source::Vbr => "모양·경도·회전을 고정 마스크로 근사합니다. 필압은 기본값을 씁니다.".into(),
                Source::Gbr if self.items.len() == 1 => format!(
                    "적용 간격 {:.1}% · 현재 그리기 색을 씁니다.",
                    first.preset.brush.spacing * 100.
                ),
                Source::Gbr => {
                    "모양과 간격을 가져옵니다. 현재 색을 씁니다.".into()
                }
                Source::Pat => "GIMP 패턴 한 칸에서 알파나 명암을 선택합니다. 현재 색으로 그리며 패턴은 반복되지 않습니다.".into(),
                Source::Gih if self.items.iter().all(|item|item.source_info==first.source_info) => format!(
                    "개별 팁으로 가져옵니다. 전환 제외 · {}",first.source_info.as_deref().unwrap_or_default()),
                Source::Gih => concat!(
                    "각 모양을 개별 브러시로 가져옵니다. ",
                    "팁 전환 규칙은 제외됩니다."
                )
                .into(),
                Source::Psd | Source::Painting(_) => concat!(
                    "저장된 통합 이미지의 알파나 명암을 선택합니다. ",
                    "레이어·애니메이션·저장 선택·ICC 변환은 제외됩니다."
                ).into(),
                Source::Netpbm(_) => "8비트 마스크 · 흰 바탕의 선은 어두운 부분, 흰색이 불투명한 마스크는 밝은 부분을 고르세요.".into(),
                Source::Image => "각 이미지 아래에서 알파·어두운 부분·밝은 부분을 선택합니다."
                .into(),
                Source::Preset => {
                    "필압·간격과 브러시 속성을 유지합니다.".into()
                }
            }
        };
        if bundled && !packing {
            info.insert_str(
                0,
                "Krita 묶음 · 패턴은 한 칸만 사용 · KPP 설정 제외 · ",
            );
        }
        if self
            .items
            .iter()
            .any(|i| i.original.into_iter().max().unwrap() > 256)
        {
            info.push_str(" · 최대 256px");
        }
        let note = egui::RichText::new(&info).size(
            egui::TextStyle::Body.resolve(ui.style()).size.clamp(12., 18.),
        );
        if compact {
            ui.add(egui::Label::new(note).truncate()).on_hover_text(&info);
        } else {
            ui.add(egui::Label::new(note).wrap());
        }
        ui.separator();
        let width =
            ui.available_width() - ui.spacing().scroll.allocated_width() - 4.;
        let columns = if self.list_view {
            1
        } else {
            ((width + 6.) / if large { 164. } else { 144. }).floor().max(1.)
                as usize
        };
        let apply = self.keys.apply_shortcut(ui.ctx());
        let preview = !egui::Popup::is_any_open(ui.ctx())
            && !self.filter.composing(ui)
            && ui.input_mut(|input| {
                let mut toggle = false;
                input.events.retain(|event| {
                    if let egui::Event::Key {
                        key: egui::Key::P,
                        pressed: true,
                        modifiers,
                        repeat,
                        ..
                    } = event
                        && modifiers.command_only()
                    {
                        toggle |= !repeat;
                        return false;
                    }
                    true
                });
                toggle
            });
        let mut count = self.items.iter().filter(|i| i.selected).count();
        let before_count = count;
        // A search field may consume the commit event while rendering.
        let composing = self.filter.composing(ui);
        let results = self.filter.show(
            ui,
            &mut self.items,
            slots,
            &mut count,
            columns,
            library,
            self.pack.is_some_and(Output::single),
        );
        let composing = composing || self.filter.composing(ui);
        let visible = &results.indices;
        if results.edit_spacing {
            self.edit_spacing(visible);
            ui.ctx().request_repaint();
            return None;
        }
        let allow_keys = !composing && !egui::Popup::is_any_open(ui.ctx());
        let mut restore =
            allow_keys && super::filter::pressed(ui, egui::Key::F8, true);
        let mut only = results.isolate;
        if allow_keys && super::filter::pressed(ui, egui::Key::F8, false) {
            only = visible.get(results.cursor.unwrap_or(0)).copied();
        }
        let mut edit_index = None;
        if !library && !composing && super::edit::f2(ui) {
            edit_index = visible.get(results.cursor.unwrap_or(0)).copied();
        }
        let filtered = visible.len() != self.items.len();
        let marked =
            visible.iter().filter(|&&i| self.items[i].selected).count();
        let mut format_changed = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(format) = &mut self.pack {
                let before = *format;
                format.picker(ui, converting, composing);
                if *format != before {
                    format_changed = true;
                    slots = if format.single() { 1 } else { capacity };
                    self.converted = None;
                    ui.ctx().request_repaint();
                }
            } else {
                group_picker(ui, &mut self.category, composing);
            }
            if preview { self.strokes = !self.strokes; }
            for (stroke, kind, tip) in [
                (false, widgets::Icon::Material, "끝 모양 · Brush tip · Ctrl/Cmd+P"),
                (true, widgets::Icon::Brush, "획 보기 · Preview stroke · Ctrl/Cmd+P"),
            ] {
                let button = widgets::icon(ui, kind, self.strokes == stroke, tip);
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new(("tip-view", if stroke { "stroke" } else { "tip" })), button.rect));
                if button.clicked() { self.strokes = stroke; }
            }
            let single = self.pack.is_some_and(Output::single);
            let all = marked > 0 && (marked == visible.len() || count >= slots);
            let label = if all {
                if filtered { "결과 해제" } else { "선택 해제" }
            } else if count >= slots {
                "한도 도달"
            } else if single {
                "첫 항목"
            } else if visible.len() - marked > slots.saturating_sub(count) {
                "한도까지"
            } else if filtered {
                "결과 선택"
            } else {
                "전체 선택"
            };
            let hint = format!("표시한 항목만 선택 또는 해제 · Shift+F3\n최대 {}개 더 선택 가능 · Select or clear results only",slots.saturating_sub(count));
            let toggle = ui
                .add_enabled(
                    !visible.is_empty() && (all || count < slots),
                    egui::Button::new(label),
                )
                .on_hover_text(hint)
                .on_disabled_hover_text("F3으로 선택 확인 · F8로 하나만 선택 · Inspect hidden checks or isolate a tip");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("tip-filter", "toggle")),
                    toggle.rect,
                )
            });
            if toggle.clicked() || (toggle.enabled() && results.toggle_visible) {
                for &index in visible {
                    let item = &mut self.items[index];
                    if all && item.selected {
                        item.selected = false;
                        count -= 1;
                    } else if !all && !item.selected && count < slots {
                        item.selected = true;
                        count += 1;
                    }
                }
                ui.ctx().request_repaint();
            }
            if !single && self.repeats > 0 && self.items.len() > 1 {
                let fresh = ui
                    .add_enabled(
                        !visible.is_empty(), egui::Button::new("새 모양만"),
                    )
                    .on_hover_text(concat!(
                        "표시 중인 항목에서 저장된 모양을 빼고 한 모양씩 선택합니다.\n",
                        "기존 선택을 우선하며 숨긴 선택은 유지합니다.\n",
                        "기본 도형 프리셋은 비교하지 않습니다.\n",
                        "Select unique new tips in results · Keep hidden selections",
                    ));
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("tip-filter", "new")), fresh.rect,
                    )
                });
                if fresh.clicked() {
                    count = super::duplicates::select_new(
                        &mut self.items, visible, slots,
                    );
                    ui.ctx().request_repaint();
                }
            }
            let (scope,selection_hint) = if single {
                ("단일", "우클릭 또는 F8로 한 개만 선택 · Select exactly one tip")
            } else if converting {
                ("파일", "새 파일 하나에 최대 64개 · Up to 64 per output file")
            } else if packing {
                ("선택", "선택한 수 / 전체 · Selected / Total")
            } else {
                ("보관함", "선택한 수 / 남은 자리 · Selected / Available library slots")
            };
            let warning = count > slots || (single && count == 0);
            let text = egui::RichText::new(format!("{scope} {count} / {slots}"))
                .size(egui::TextStyle::Body.resolve(ui.style()).size.clamp(13.,18.));
            ui.label(if warning {text.color(ui.visuals().warn_fg_color)} else {text})
                .on_hover_text(selection_hint);
            if self.previous_selection.is_some() {
                let undo = widgets::icon(ui, widgets::Icon::Undo, false,
                    "이전 선택 복원 · Restore previous checks · Shift+F8");
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new(("tip-filter","restore")),undo.rect));
                restore |= undo.clicked();
            }
        });
        if let Some(format) = self.pack {
            count -=
                super::pack::remove_incompatible(ui, &mut self.items, format);
        }
        if filtered {
            let hidden = count
                - visible.iter().filter(|&&i| self.items[i].selected).count();
            let hint = concat!(
                "검색 결과 밖의 선택도 함께 저장합니다.",
                " · Hidden selections are included."
            );
            let text = egui::RichText::new(format!(
                "결과 {}개 · 숨겨진 선택 {hidden}개",
                visible.len()
            ))
            .size(
                egui::TextStyle::Body.resolve(ui.style()).size.clamp(12., 17.),
            );
            ui.label(if hidden > 0 {
                text.color(ui.visuals().warn_fg_color)
            } else {
                text.weak()
            })
            .on_hover_text(hint);
        }
        if self.page_controls(ui, visible, slots, allow_keys) {
            return None;
        }
        let tile = egui::vec2(
            (width + 6.) / columns as f32 - 6.,
            if self.list_view {
                if large { 68. } else { 56. }
            } else if compact {
                99.
            } else {
                130.
            },
        );
        let picker_height = if has_images {
            ui.spacing().interact_size.y.max(
                ui.text_style_height(&egui::TextStyle::Button)
                    + 2. * ui.spacing().button_padding.y,
            ) + 5.
        } else {
            0.
        };
        let row_height = tile.y + picker_height;
        let mut stroke_budget = 2;
        let mut changed = results.masks_changed;
        let rows = visible.len().div_ceil(columns);
        let room = screen.y
            - (ui.cursor().top() - ui.min_rect().top())
            - if large { 117. } else { 95. };
        let height =
            room.clamp(60., if self.list_view { 444. } else { 402. }).min(
                self.items.len().div_ceil(columns) as f32 * (row_height + 6.)
                    - 6.,
            );
        let single = self.pack.is_some_and(Output::single);
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("brush-tips")
            .auto_shrink([false, false])
            .max_height(height)
            .min_scrolled_height(height);
        if results.reset || (view_changed && results.cursor.is_none()) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        if results.scroll_to_cursor
            && let Some(index) = results.cursor
        {
            let y = (index / columns) as f32 * (row_height + 6.);
            scroll = scroll.vertical_scroll_offset(
                (y - (height - row_height) / 2.).max(0.),
            );
        }
        if visible.is_empty() {
            ui.allocate_ui(egui::vec2(width, height), |ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("일치하는 항목이 없습니다.")
                            .size(15.),
                    );
                    let reset = ui.button("필터 초기화").on_hover_text(
                        "체크한 항목 유지 · Clear filters and keep checks",
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("tip-filter", "reset")),
                            reset.rect,
                        )
                    });
                    if reset.clicked() && !composing {
                        self.filter = Default::default();
                        self.filter.keep_position(&self.items);
                        ui.ctx().request_repaint();
                    }
                });
            });
        } else {
            scroll.show_rows(ui, row_height, rows, |ui, range| {
                for row in range {
                    ui.horizontal(|ui| {
                        let end = ((row + 1) * columns).min(visible.len());
                        for pos in row * columns..end {
                            let index = visible[pos];
                            let item = &mut self.items[index];
                            let old = item.selected;
                            ui.push_id(index, |ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(tile.x, row_height),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.y = 3.;
                                        let size = if item.masks.is_some() {
                                            tile
                                        } else {
                                            egui::vec2(tile.x, row_height)
                                        };
                                        match item.tile(
                                            ui,
                                            size,
                                            single || count < slots,
                                            self.strokes,
                                            self.list_view,
                                            mixed,
                                            library,
                                            &mut stroke_budget,
                                            results.cursor == Some(pos),
                                            results.scroll_to_cursor
                                                && results.cursor == Some(pos),
                                        ) {
                                            TileAction::Edit => {
                                                edit_index = Some(index)
                                            }
                                            TileAction::Only => {
                                                only = Some(index)
                                            }
                                            TileAction::None => {}
                                        }
                                        changed |= item.mask_picker(ui, tile.x);
                                    },
                                );
                            });
                            if single && !old && item.selected {
                                // Clicking another single tip replaces the selection.
                                // Restore the pre-click state for the undo checkpoint.
                                item.selected = false;
                                only = Some(index);
                            } else if item.selected != old {
                                if old {
                                    count -= 1;
                                } else {
                                    count += 1;
                                }
                                ui.ctx().request_repaint();
                            }
                        }
                    });
                }
            });
        }
        if before_count != count {
            self.converted = None;
        }
        // Keep screenshot capture in sync with the visible, budgeted previews.
        self.preview_pending = stroke_budget == 0;
        if self.preview_pending {
            ui.ctx().request_repaint();
        }
        if changed {
            ui.ctx().request_repaint();
            self.repeats = super::duplicates::annotate(&mut self.items);
        }
        ui.separator();
        if restore && self.previous_selection.is_some() {
            self.restore_selection();
            ui.ctx().request_repaint();
            return None;
        }
        if let Some(index) = only {
            self.select_only(index);
            ui.ctx().request_repaint();
            return None;
        }
        if let Some(index) = edit_index {
            self.edit_tip(index);
            ui.ctx().request_repaint();
            return None;
        }
        // Anchor both buttons to the top so a large font cannot shift the
        // second button when the first one expands the row.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let valid = count > 0 && count <= slots
                && self.pack.is_none_or(|f| {
                    f.accepts(count) && super::pack::unsupported(&self.items, f) == 0
                });
            let sheet = self.pack == Some(super::pack::Output::Sheet);
            let pipe = self.pack == Some(super::pack::Output::Pipe);
            let label = if single && count != 1 {
                "1개만 선택".to_owned()
            } else if pipe {
                "GIH 설정…".to_owned()
            } else if sheet {
                "시트 배치…".to_owned()
            } else if packing {
                "저장 위치…".to_owned()
            } else if count > slots {
                format!("{slots}개까지")
            } else if count == 0 {
                "가져오기".to_owned()
            } else {
                format!("{count}개 추가")
            };
            if ui
                .add_enabled_ui(valid, |ui| {
                    widgets::primary_button(
                        ui,
                        &label,
                        if large { 142. } else { 112. },
                    )
                })
                .inner
                .on_hover_text(format!(
                    "{} · {}",
                    if pipe {
                        "팁 순서와 전환 방식 · Configure image pipe"
                    } else if sheet {
                        "PNG 한 장으로 내보내기 · Arrange PNG sheet"
                    } else if single {
                        "단일 파일로 저장 · Save one tip without ZIP"
                    } else if packing {
                        "선택한 브러시를 ZIP으로 저장 · Export brush ZIP"
                    } else {
                        "선택한 모양을 새 브러시로 저장 · Import selected tips"
                    },
                    widgets::dialog_keys::APPLY
                ))
                .clicked()
                || (apply && valid && !format_changed)
            {
                return Some(true);
            }
            if widgets::action_button(ui, "취소", 76.)
                .on_hover_text("취소 · Cancel · Esc")
                .clicked()
            {
                return Some(false);
            }
            if !library && free > 0 {
                let label = if converting { "등록으로" } else { "변환" };
                let hint = if converting {
                    "등록 화면으로 · Return to import · F7"
                } else {
                    "보관함에 추가하지 않고 새 파일로 저장 · Convert without installing · F7"
                };
                let icon = if converting { widgets::Icon::Import } else { widgets::Icon::SaveAs };
                let toggle = if ui.available_width() > if converting { 136. } else { 96. } {
                    widgets::labeled_action(ui,icon,label,hint,false,true)
                } else {
                    widgets::icon(ui,icon,converting,hint)
                };
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new(("tip-convert","toggle")),toggle.rect));
                if toggle.clicked() || (!composing
                    && !egui::Popup::is_any_open(ui.ctx())
                    && super::filter::pressed(ui, egui::Key::F7, false)) {
                    if converting {
                        self.previous_output = self.pack.take();
                    } else {
                        self.pack = self.previous_output.take().or(Some(Output::Zip(crate::brushes::export::Format::Preset)));
                    }
                    self.converted = None;
                    self.filter.refocus();
                    ui.ctx().request_repaint();
                    return None;
                }
            }
            if !library && keyboard_help(ui, valid, self.items.len() == 1) {
                *guide = Some(super::guide::Guide::keyboard());
                ui.ctx().request_repaint();
            }
            None
        })
        .inner
    }
}

fn keyboard_help(ui: &mut egui::Ui, valid: bool, single: bool) -> bool {
    let key = if valid {
        widgets::dialog_keys::APPLY
    } else if single {
        "Shift+F3"
    } else {
        "Enter"
    };
    let font = egui::FontId::proportional(
        egui::TextStyle::Button.resolve(ui.style()).size.clamp(12., 16.),
    );
    let text = ui.painter().layout_no_wrap(
        key.into(),
        font,
        ui.visuals().text_color(),
    );
    let room = ui.available_width();
    if room < 28. {
        return false;
    }
    let show_key = room >= text.size().x + 34.;
    let width = if show_key { text.size().x + 34. } else { 28. };
    let hint = "키보드 안내 · Keyboard shortcuts";
    let response = ui
        .add(
            egui::Button::new("")
                .frame_when_inactive(false)
                .min_size(egui::vec2(width, ui.min_rect().height().max(24.))),
        )
        .on_hover_text(hint);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint)
    });
    let left = response.rect.left_center();
    let slot = egui::Rect::from_center_size(
        left + egui::vec2(14., 0.),
        egui::Vec2::splat(22.),
    );
    widgets::paint_flat_icon(ui, slot, widgets::Icon::Keyboard, false, 20.);
    if show_key {
        ui.painter().galley(
            left + egui::vec2(28., -text.size().y / 2.),
            text,
            ui.visuals().text_color(),
        );
    }
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("tip-guide", "keyboard")), response.rect)
    });
    response.clicked()
}

pub(super) fn group_picker(
    ui: &mut egui::Ui,
    current: &mut ToolCategory,
    composing: bool,
) {
    if !composing
        && !egui::Popup::is_any_open(ui.ctx())
        && !ui.input(|i| {
            i.events.iter().any(|e| matches!(e, egui::Event::Ime(_)))
        })
    {
        let groups = ToolCategory::ALL;
        let next = super::filter::pressed(ui, egui::Key::F6, false);
        let previous = super::filter::pressed(ui, egui::Key::F6, true);
        if next != previous
            && let Some(position) = groups.iter().position(|g| g == current)
        {
            let step = if next { 1 } else { groups.len() - 1 };
            *current = groups[(position + step) % groups.len()];
            ui.ctx().request_repaint();
        }
    }
    let size = egui::TextStyle::Button.resolve(ui.style()).size;
    egui::ComboBox::from_id_salt("brush-destination")
        .width((size*5.+38.).max(110.))
        .selected_text(current.label())
        .show_ui(ui, |ui| {
            for group in ToolCategory::ALL {
                ui.horizontal(|ui|{
                    let (slot,icon)=ui.allocate_exact_size(egui::Vec2::splat(23.),egui::Sense::click());
                    widgets::paint_flat_icon(ui,slot,group.icon(),group==*current,21.);
                    if ui.selectable_label(group==*current,group.label()).clicked() || icon.clicked() {
                        *current=group;
                        ui.close();
                    }
                });
            }
        })
        .response
        .on_hover_text("보조 도구 분류 · Sub tool group\nF6 다음 · Next   Shift+F6 이전 · Previous");
}
