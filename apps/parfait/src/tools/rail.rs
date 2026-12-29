//! Tool categories stay in a stable order. A second tap or context click
//! opens a local picker, including presets moved here by the artist.
use super::{BrushGroup, Parfait, ToolCategory, egui, widgets};
use crate::shortcuts::Command;
use egui::{Rect, Ui, vec2};

impl ToolCategory {
    pub(crate) fn english(self) -> &'static str {
        match self {
            Self::Operation => "Operation",
            Self::Move => "Navigation",
            Self::Selection => "Selection",
            Self::AutoSelect => "Auto select",
            Self::Picker => "Eyedropper",
            Self::Pen => "Pen",
            Self::Pencil => "Pencil",
            Self::Brush => "Brush",
            Self::Airbrush => "Airbrush",
            Self::Decoration => "Decoration",
            Self::Eraser => "Eraser",
            Self::Blend => "Blend",
            Self::Fill => "Fill",
            Self::Gradient => "Gradient",
            Self::Figure => "Shape",
            Self::Text => "Text",
        }
    }
}

#[derive(Clone, Copy, Debug, Hash)]
enum Choice {
    Native(u64),
    Brush(usize),
}

impl Parfait {
    pub(crate) fn tool_icons_ui(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let columns = ((width + 1.) / 28.).floor().max(1.) as usize;
        let count = ToolCategory::ALL.len();
        let single = columns == 1;
        let room = ui.available_height().min(ui.clip_rect().height());
        let grouped = single && room >= 535.;
        let gap = if grouped { 7. } else { 0. };
        let height = count.div_ceil(columns) as f32 * 28. - 1. + 2. * gap;
        let (grid, _) =
            ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        let temporary = self.temporary_tool_active(ui.ctx());
        let enabled = self.documents.active_session.editing.stroke.is_none()
            && !self.documents.active_session.view.canvas_gesture_active()
            && !self.documents.active_session.layer_ui.list.owns_pointer();
        let mut origin = grid.min;
        if single {
            origin.x += ((width - 27.) * 0.5).floor().max(0.);
        }
        for (i, category) in ToolCategory::ALL.into_iter().enumerate() {
            if grouped
                && matches!(category, ToolCategory::Pen | ToolCategory::Fill)
            {
                let y = origin.y + i as f32 * 28. + gap * 0.5;
                ui.painter().hline(
                    grid.shrink(5.).x_range(),
                    y,
                    ui.visuals().widgets.noninteractive.bg_stroke,
                );
                origin.y += gap;
            }
            let start =
                origin + 28. * vec2((i % columns) as f32, (i / columns) as f32);
            let rect = Rect::from_min_size(start, vec2(27., 27.));
            let mut cell = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("tool_category", i))
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            if !enabled {
                cell.visuals_mut().disabled_alpha = 1.;
                cell.disable();
            }
            self.rail_button(&mut cell, category, temporary);
        }
        ui.separator();
        ui.scope(|ui| {
            if !enabled && ui.is_enabled() {
                ui.visuals_mut().disabled_alpha = 1.;
                ui.disable();
            }
            self.color_slots(ui, width < 96.);
        });
    }

    fn rail_button(
        &mut self,
        ui: &mut Ui,
        category: ToolCategory,
        temporary: bool,
    ) {
        let selected = self.tools.category == category;
        let button = widgets::flat_icon(
            ui,
            category.icon(),
            selected,
            category.label(),
            27.,
        );
        let rect = button.rect;
        let v = ui.visuals();
        if selected && temporary {
            let center = rect.right_top() + vec2(-5., 5.);
            ui.painter().circle_filled(center, 4., v.extreme_bg_color);
            ui.painter().circle_filled(center, 2.5, v.warn_fg_color);
        }
        let pos = rect.right_bottom() - vec2(3., 3.);
        ui.painter().add(egui::Shape::convex_polygon(
            vec![pos, pos - vec2(4., 0.), pos - vec2(0., 4.)],
            if selected {
                v.selection.stroke.color
            } else {
                v.weak_text_color().gamma_multiply(0.65)
            },
            egui::Stroke::NONE,
        ));
        let button = button.on_hover_ui(|ui| {
            ui.label(category.english());
            if selected && let Some(text) = self.spring_hint(ui.ctx()) {
                ui.strong(text);
            }
            ui.weak("다시 누르거나 우클릭하면 보조 도구 선택 · Sub tools");
        });
        let popup_id = egui::Popup::default_response_id(&button);
        let preview = category == ToolCategory::Selection
            && ui
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("capture_tool_menu"))
                })
                .unwrap_or(false);
        if button.secondary_clicked() || preview {
            egui::Popup::open_id(ui.ctx(), popup_id);
        }
        let mut popup = egui::Popup::menu(&button)
            .align(egui::RectAlign::RIGHT_START)
            .gap(4.);
        if !selected {
            popup = popup.open_memory(None);
            if button.clicked() {
                self.choose_tool_category(category);
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        }
        let screen = ui.ctx().content_rect();
        let width = (screen.width() - 20.).clamp(30., 258.);
        if screen.width() < 315. || screen.height() < 420. {
            popup = popup
                .at_position(screen.min + vec2(4., 4.))
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[]);
        }
        popup.width(width).show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 2.;
            let height = (screen.height() - 42.).clamp(36., 375.);
            ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
            egui::ScrollArea::vertical()
                .max_height(height)
                .min_scrolled_height(30.)
                .show(ui, |ui| {
                    self.rail_choices(ui, category);
                });
        });
    }

    fn rail_choices(&mut self, ui: &mut Ui, category: ToolCategory) {
        if ui.available_width() > 145. {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "{} · {}",
                        category.label(),
                        category.english()
                    ))
                    .strong(),
                )
                .truncate(),
            );
        } else {
            ui.add(egui::Label::new(category.label()).truncate());
        }
        ui.separator();
        let mut choice = None;
        let mut any = false;
        for tool in
            self.tools.subtools.iter().filter(|t| t.category == category)
        {
            any = true;
            let selected = Some(tool.id) == self.tools.active_id
                && self.navigation_tool != 0;
            let item = Choice::Native(tool.id);
            if choice_button(
                ui,
                item,
                &tool.name,
                tool.kind.icon(),
                self.keymap.hint(tool.kind.command()),
                selected,
            ) {
                choice = Some(item);
            }
        }
        for (i, preset) in self.presets.iter().enumerate() {
            if self.tools.preset_category(preset) != category {
                continue;
            }
            any = true;
            let item = Choice::Brush(i);
            let cmd = Command::BrushPreset(i as u8);
            if choice_button(
                ui,
                item,
                &crate::brushes::brush_label(&preset.name),
                BrushGroup::of(&preset.brush).icon(),
                self.keymap.hint(cmd),
                self.command_selected(cmd),
            ) {
                choice = Some(item);
            }
        }
        if !any {
            ui.weak("보조 도구 팔레트에서 이 분류에 도구를 추가하세요.");
        }
        if let Some(choice) = choice {
            match choice {
                Choice::Native(id) => {
                    self.tools.category = category;
                    self.choose_subtool(id);
                }
                Choice::Brush(index) => {
                    self.execute_command(
                        Command::BrushPreset(index as u8),
                        ui.ctx(),
                    );
                    self.brush_library.reveal = Some(index);
                }
            }
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            ui.close();
        }
    }
}

fn choice_button(
    ui: &mut Ui,
    item: Choice,
    name: &str,
    icon: widgets::Icon,
    hint: &str,
    selected: bool,
) -> bool {
    let height = (ui.text_style_height(&egui::TextStyle::Button) + 7.).max(27.);
    let width = ui.available_width();
    let response = ui
        .push_id(item, |ui| {
            ui.add_sized(
                [width, height],
                egui::Button::new("").selected(selected),
            )
        })
        .inner;
    let r = response.rect;
    let tight = width < 120.;
    if !tight {
        widgets::paint_flat_icon(
            ui,
            Rect::from_center_size(
                r.left_center() + vec2(15., 0.),
                vec2(22., 22.),
            ),
            icon,
            selected,
            21.,
        );
    }
    let color = if selected {
        ui.visuals().selection.stroke.color
    } else {
        ui.visuals().text_color()
    };
    let mut font = egui::TextStyle::Button.resolve(ui.style());
    if tight {
        font.size = font.size.min(12.);
    }
    let mut right = r.right() - 6.;
    if !hint.is_empty() && width > 135. {
        let keys = crate::ui_text::fit_name(
            ui,
            hint,
            width * 0.34,
            egui::FontId::proportional(12.),
            ui.visuals().weak_text_color(),
        );
        right -= keys.size().x;
        ui.painter_at(r).galley(
            egui::pos2(right, r.center().y - keys.size().y / 2.),
            keys,
            color,
        );
        right -= 9.;
    }
    let left = r.left() + if tight { 3. } else { 30. };
    let label_width = (right - left).max(1.);
    let text = if tight {
        let mut job =
            egui::text::LayoutJob::simple_singleline(name.into(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(label_width);
        ui.painter().layout_job(job)
    } else {
        crate::ui_text::fit_name(ui, name, label_width, font, color)
    };
    ui.painter_at(r).galley(
        egui::pos2(left, r.center().y - text.size().y / 2.),
        text,
        color,
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            name,
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new(("rail_choice", item)), r));
    if response.has_focus() {
        response.scroll_to_me(None);
    }
    response.on_hover_text(name).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::ToolKind;
    use egui::{Event, Id, PointerButton};

    #[test]
    fn detached_rail_menu_fits_its_minimum_window_width() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        ctx.data_mut(|d| d.insert_temp(Id::new("capture_tool_menu"), true));
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(64., 340.));
        for _ in 0..4 {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.tool_icons_ui(ui),
            )
            .textures_delta
            .clear();
        }
        for t in app
            .tools
            .subtools
            .iter()
            .filter(|t| t.category == ToolCategory::Selection)
        {
            let row = ctx
                .data(|d| {
                    d.get_temp::<Rect>(Id::new((
                        "rail_choice",
                        Choice::Native(t.id),
                    )))
                })
                .unwrap();
            assert!(
                row.left() >= 0.
                    && row.right() <= screen.right()
                    && row.width() >= 30.,
                "{row:?}"
            );
        }
    }

    #[test]
    fn tool_rail_opens_specific_subtools_without_overwriting_the_brush() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        let doc = app.documents.active_session.document.clone();
        let preset = app.presets[0].name.clone();
        app.tools.assign(preset.clone(), ToolCategory::Move);
        let zoom = app
            .tools
            .subtools
            .iter()
            .find(|s| s.kind == ToolKind::ZoomOut)
            .unwrap()
            .id;
        let draw = |app: &mut Parfait, events| {
            let mut frame = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_ui(ui),
            );
            frame.textures_delta.clear();
        };
        let click = |app: &mut Parfait, id: Id, button| {
            let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
            assert!(ctx.content_rect().contains_rect(rect), "{rect:?}");
            let pos = rect.center();
            draw(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                draw(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Default::default(),
                    }],
                );
            }
            for _ in 0..3 {
                draw(app, vec![]);
            }
        };
        for _ in 0..3 {
            draw(&mut app, vec![]);
        }
        let hand = Id::new(("flat_icon", ToolCategory::Move.label()));
        click(&mut app, hand, PointerButton::Secondary);
        assert!(egui::Popup::is_any_open(&ctx));
        assert_eq!(app.tools.category, ToolCategory::Pen);
        click(
            &mut app,
            Id::new(("rail_choice", Choice::Native(zoom))),
            PointerButton::Primary,
        );
        assert_eq!(app.active_tool(), Some(ToolKind::ZoomOut));
        assert!(!egui::Popup::is_any_open(&ctx));
        click(&mut app, hand, PointerButton::Primary);
        click(
            &mut app,
            Id::new(("rail_choice", Choice::Brush(0))),
            PointerButton::Primary,
        );
        assert_eq!(app.tools.category, ToolCategory::Move);
        assert_eq!(app.active_tool(), None);
        assert_eq!(app.tip_name, preset);
        app.brush.size = 44.;
        click(&mut app, hand, PointerButton::Primary);
        assert_eq!(app.brush.size, 44.);
        assert!(egui::Popup::is_any_open(&ctx));
        draw(
            &mut app,
            vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(app.brush.size, 44.);
        assert_eq!(app.documents.active_session.document, doc);
    }
}
