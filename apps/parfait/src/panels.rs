use crate::shortcuts::Command;
use crate::{
    app::Parfait,
    widgets::{self, Icon},
};
use eframe::egui::{self, Color32, RichText};

impl Parfait {
    pub(crate) fn canvas_document_strip(&mut self, ui: &mut egui::Ui) {
        if self.tabs.enabled {
            self.document_tabs_ui(ui);
            return;
        }
        egui::Panel::top("document_tab")
            .frame(
                egui::Frame::NONE
                    .fill(crate::theme::tone(
                        ui,
                        46,
                        ui.visuals().extreme_bg_color,
                    ))
                    .inner_margin(egui::Margin::symmetric(5, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [180_f32.min(ui.available_width() * 0.25), 20.],
                        egui::Button::new(format!(
                            "{}{}",
                            self.documents.active_session.document.name,
                            if self.project_is_modified() { " *" } else { "" }
                        ))
                        .truncate()
                        .fill(ui.visuals().selection.bg_fill),
                    )
                    .on_hover_text(
                        &self.documents.active_session.document.name,
                    );
                    ui.label(
                        RichText::new(format!(
                            "{:.1}%",
                            self.documents.active_session.view.zoom * 100.
                        ))
                        .small()
                        .weak(),
                    );
                });
            });
    }
    pub fn bottom_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::NONE
                    .fill(crate::theme::tone(
                        ui,
                        48,
                        ui.visuals().extreme_bg_color,
                    ))
                    .inner_margin(egui::Margin::symmetric(4, 1)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.;
                    self.status_view_controls(ui);
                    self.hidden_selection_status(ui);
                    self.canvas_label_status(ui);
                    self.status_notice_ui(ui);
                });
            });
    }

    fn status_view_controls(&mut self, ui: &mut egui::Ui) {
        // Keep the hit areas stationary as "0°" becomes "−179.5°" or
        // zoom passes 1000%. Always budget for notifications and the menu.
        let width = ui.available_width();
        let field = widgets::NumericField::fit(
            ui,
            "8888.8%",
            48.,
            egui::vec2(62., 20.),
        );
        let remaining = width - 2. * field.size.x;
        let wide = remaining >= 465.;
        let show_steps = remaining >= 245.;
        let buttons = if wide {
            10
        } else if show_steps {
            4
        } else {
            0
        };
        let rail =
            ((remaining - 140. - 23. * buttons as f32) / 2.).floor().min(85.);
        ui.spacing_mut().slider_width = rail.max(24.);
        ui.scope(|ui| {
            field.fit_slider(ui);
            let mut zoom = self.documents.active_session.view.zoom * 100.;
            let number = crate::navigator::zoom_number(ui, &field, &mut zoom);
            let moved = rail >= 24. && crate::navigator::zoom_slider(ui, &mut zoom).changed();
            if number.changed() || moved {
                self.documents.active_session.view.request_zoom(
                    crate::canvas::ViewZoom::Scale(zoom / 100.),
                );
            }
            if show_steps {
                for command in [
                    Command::ZoomOut, Command::ZoomIn, Command::ActualSize,
                    Command::FitCanvas, Command::FitToNavigator,
                ] {
                    if wide || !matches!(command, Command::ActualSize | Command::FitToNavigator) {
                        self.view_button(ui, command, 20., false);
                    }
                }
            }
            ui.separator();
            let mut angle = self.documents.active_session.view.angle_degrees();
            let angle_input = field.add(ui, crate::navigator::angle_input(&mut angle))
                .on_hover_text("표시 회전각 · View angle · 클릭하여 직접 입력 · 드래그하여 미세 조정");
            let rotated = rail >= 24. && crate::navigator::rotation_slider(
                ui, &mut angle, self.display.rotation_step,
            ).changed();
            if angle_input.changed() || rotated {
                self.documents.active_session.view.rotate_to(angle.to_radians());
            }
            if show_steps {
                for command in [
                    Command::RotateLeft, Command::RotateRight, Command::ResetRotation,
                    Command::FlipHorizontal, Command::FlipVertical,
                ] {
                    if wide || command == Command::ResetRotation {
                        self.view_button(ui, command, 20., false);
                    }
                }
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("status_zoom"), number.rect);
                d.insert_temp(egui::Id::new("status_angle"), angle_input.rect);
            });
        });
        let more = widgets::flat_icon(
            ui,
            Icon::More,
            false,
            "배율 · 회전 · 반전 · View controls",
            20.,
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("status_view_menu"), more.rect)
        });
        egui::Popup::menu(&more).show(|ui| self.view_controls_menu(ui));
    }

    pub(crate) fn tool_icons_ui(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = egui::vec2(1., 1.);
        let columns =
            ((ui.available_width() + 1.) / 28.).floor().max(1.) as usize;
        egui::Grid::new("tool_categories").spacing(egui::vec2(1., 1.)).show(
            ui,
            |ui| {
                for (index, category) in
                    crate::tools::ToolCategory::ALL.into_iter().enumerate()
                {
                    ui.push_id(("tool_category", index), |ui| {
                        if widgets::flat_icon(
                            ui,
                            category.icon(),
                            self.tools.category == category,
                            category.label(),
                            27.,
                        )
                        .clicked()
                        {
                            self.choose_tool_category(category);
                        }
                    });
                    if (index + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            },
        );
        ui.separator();
        self.color_slots(ui, ui.available_width() < 96.);
    }
    pub fn update_previews(&mut self, ctx: &egui::Context) {
        self.render_cache.ensure_session(self.documents.active_session.key);
        // Thumbnails catch up on pen-up; the canvas/navigator remain live.
        if self.documents.active_session.editing.stroke.is_some()
            || self.render_cache.preview_revision
                == self.documents.active_session.document.revision
        {
            return;
        }
        self.render_cache
            .layer_previews
            .truncate(self.documents.active_session.document.layers.len());
        self.render_cache.mask_previews.resize_with(
            self.documents.active_session.document.layers.len(),
            || None,
        );
        for (i, layer) in
            self.documents.active_session.document.layers.iter().enumerate()
        {
            let cached = self.render_cache.thumbnail_sources.get(i);
            let pixels_changed = cached.is_none_or(|old| {
                old.id != layer.id
                    || old.kind != layer.kind
                    || !std::sync::Arc::ptr_eq(&old.pixels, &layer.pixels)
            });
            let mask_changed = cached.is_none_or(|old| {
                old.id != layer.id
                    || !same_thumbnail_mask(&old.mask, &layer.mask)
            });
            if mask_changed {
                if let Some(mask) = &layer.mask {
                    let mut pixels = Vec::with_capacity(40 * 40 * 4);
                    for row in 0..40 {
                        for column in 0..40 {
                            let index = (row
                                * self.documents.active_session.document.height
                                / 40
                                * self.documents.active_session.document.width
                                + column
                                    * self
                                        .documents
                                        .active_session
                                        .document
                                        .width
                                    / 40)
                                as usize;
                            let value = mask.coverage.value(index);
                            pixels
                                .extend_from_slice(&[value, value, value, 255]);
                        }
                    }
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [40, 40],
                        &pixels,
                    );
                    if let Some(texture) =
                        &mut self.render_cache.mask_previews[i]
                    {
                        texture.set(image, egui::TextureOptions::LINEAR);
                    } else {
                        self.render_cache.mask_previews[i] =
                            Some(ctx.load_texture(
                                format!("mask-{i}"),
                                image,
                                egui::TextureOptions::LINEAR,
                            ));
                    }
                } else {
                    self.render_cache.mask_previews[i] = None;
                }
            }
            if !pixels_changed {
                continue;
            }
            let mut pixels = Vec::with_capacity(40 * 40 * 4);
            for y in 0..40 {
                for x in 0..40 {
                    let sx =
                        x * self.documents.active_session.document.width / 40;
                    let sy =
                        y * self.documents.active_session.document.height / 40;
                    let pixel = layer.source_pixel(
                        (sy * self.documents.active_session.document.width + sx)
                            as usize,
                    );
                    let a = pixel[3] as f32 / 255.;
                    let bg = if (x / 5 + y / 5) % 2 == 0 { 210. } else { 165. };
                    for component in &pixel[..3] {
                        pixels.push(
                            (f32::from(*component) * a + bg * (1. - a)) as u8,
                        );
                    }
                    pixels.push(255);
                }
            }
            let img =
                egui::ColorImage::from_rgba_unmultiplied([40, 40], &pixels);
            if let Some(t) = self.render_cache.layer_previews.get_mut(i) {
                t.set(img, egui::TextureOptions::LINEAR);
            } else {
                self.render_cache.layer_previews.push(ctx.load_texture(
                    format!("layer-{i}"),
                    img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        self.render_cache.thumbnail_sources =
            self.documents.active_session.document.layers.clone();
        self.render_cache.preview_revision =
            self.documents.active_session.document.revision;
    }
    pub fn palette(
        &mut self,
        ui: &mut egui::Ui,
        palette: crate::workspace::Palette,
        body_height: f32,
    ) {
        use crate::workspace::Palette;
        self.render_cache.ensure_session(self.documents.active_session.key);
        if matches!(
            palette,
            Palette::Layers
                | Palette::History
                | Palette::Navigator
                | Palette::Alignment
                | Palette::WorkInfo
                | Palette::LayerProperties
        ) {
            let key = self.documents.active_session.key;
            ui.push_id(("document_palette", key), |ui| {
                self.palette_contents(ui, palette, body_height)
            });
        } else {
            self.palette_contents(ui, palette, body_height);
        }
    }

    fn palette_contents(
        &mut self,
        ui: &mut egui::Ui,
        palette: crate::workspace::Palette,
        body_height: f32,
    ) {
        use crate::workspace::Palette;
        match palette {
            Palette::Tools => self.tool_icons_ui(ui),
            Palette::QuickAccess => self.quick_access_ui(ui, body_height, None),
            Palette::Alignment => self.alignment_panel(ui),
            Palette::LayerProperties => self.layer_properties(ui),
            Palette::WorkInfo => self.work_info_panel(ui),
            Palette::SubView => self.reference_panel(ui, body_height),
            Palette::ToolSliders => self.tool_sliders(ui, body_height),
            Palette::History => self.history_palette(ui, body_height),
            Palette::Brushes => self.brush_library_ui(ui, body_height),
            Palette::Properties => self.brush_properties_ui(ui, body_height),
            Palette::Sizes => {
                let sizes = [
                    1., 2., 3., 4., 5., 7., 10., 12., 15., 20., 25., 30., 40.,
                    50., 70., 100., 150., 200.,
                ];
                let cell = ((ui.available_width() - 5. * 2.) / 6.).max(20.);
                egui::Grid::new("brush_size_grid")
                    .spacing(egui::vec2(2., 2.))
                    .show(ui, |ui| {
                        for (i, size) in sizes.into_iter().enumerate() {
                            let (r, response) = ui.allocate_exact_size(
                                egui::vec2(cell, 36.),
                                egui::Sense::click(),
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    true,
                                    format!("Brush size {size} pixels"),
                                )
                            });
                            let selected =
                                (self.active_brush_size() - size).abs() < 0.1;
                            ui.painter().rect_filled(
                                r,
                                0.,
                                if selected {
                                    ui.visuals().selection.bg_fill
                                } else {
                                    crate::theme::tone(
                                        ui,
                                        68,
                                        ui.visuals().faint_bg_color,
                                    )
                                },
                            );
                            ui.painter().circle_filled(
                                r.center_top() + egui::vec2(0., 12.),
                                size.sqrt().clamp(1., 10.),
                                Color32::from_gray(224),
                            );
                            ui.painter().text(
                                r.center_bottom() - egui::vec2(0., 3.),
                                egui::Align2::CENTER_BOTTOM,
                                format!("{size}"),
                                egui::FontId::proportional(10.),
                                Color32::from_gray(206),
                            );
                            if response.clicked() {
                                self.set_active_brush_size(size);
                            }
                            if i % 6 == 5 {
                                ui.end_row();
                            }
                        }
                    });
            }
            Palette::Swatches => self.swatch_palette_ui(ui, body_height),
            Palette::Sliders => self.slider_palette_ui(ui),
            Palette::Color => self.wheel_palette_ui(ui, body_height),
            Palette::Navigator => {
                self.navigator_ui(ui, body_height);
            }
            Palette::Layers => {
                let controls_top = ui.cursor().top();
                self.quick_mask_controls(ui);
                let active = self.documents.active_session.document.active;
                let mut opacity = self.documents.active_session.document.layers
                    [active]
                    .opacity;
                let header_height = (ui
                    .text_style_height(&egui::TextStyle::Button)
                    + 2. * ui.spacing().button_padding.y)
                    .ceil()
                    .max(20.);
                ui.scope(|ui| {
                    ui.spacing_mut().interact_size.y = header_height;
                    ui.spacing_mut().item_spacing.x = 2.;
                    ui.horizontal(|ui| {
                        self.layer_color_menu(ui, active);
                        let mut mode =
                            self.documents.active_session.document.layers
                                [active]
                                .blend_mode;
                        if self.documents.active_session.document.layers[active]
                            .kind
                            .is_paper()
                            || self.documents.active_session.document.layers
                                [active]
                                .kind
                                .is_selection()
                        {
                            ui.disable();
                        }
                        let width = ui.available_width();
                        let blend = crate::layer_controls::blend_select(
                            ui,
                            &mut mode,
                            self.documents.active_session.document.layers
                                [active]
                                .kind
                                == parfait_core::LayerKind::Folder,
                            self.documents.active_session.document.layers
                                [active]
                                .clipped,
                            (width * 0.4).clamp(66., 120.),
                        );
                        #[cfg(test)]
                        ui.data_mut(|data| {
                            data.insert_temp(
                                egui::Id::new("layer_blend"),
                                blend.rect,
                            )
                        });
                        #[cfg(not(test))]
                        let _ = blend;
                        if mode
                            != self.documents.active_session.document.layers
                                [active]
                                .blend_mode
                        {
                            self.edit_named("Layer blend mode", |document| {
                                document.layers[active].blend_mode = mode
                            });
                        }
                        let r = ui
                            .add_enabled_ui(
                                !self
                                    .documents
                                    .active_session
                                    .editing
                                    .cancelled_layer_drag,
                                |ui| {
                                    crate::layer_controls::opacity(
                                        ui,
                                        &mut opacity,
                                    )
                                },
                            )
                            .inner;
                        if r.changed()
                            && opacity
                                != self.documents.active_session.document.layers
                                    [active]
                                    .opacity
                            && self.begin_layer_edit(
                                crate::editing::LayerEditKind::Opacity,
                                active,
                                ui.input(|input| input.pointer.any_down()),
                            )
                        {
                            self.documents.active_session.document.layers
                                [active]
                                .opacity = opacity;
                            self.documents.active_session.document.touch();
                        }
                        self.layer_edit_response(
                            crate::editing::LayerEditKind::Opacity,
                            &r,
                        );
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    self.layer_flag_buttons(ui);
                    self.layer_command_icon(
                        ui,
                        Icon::LayerDetails,
                        Command::LayerDetails,
                    );
                    // Keep the pair together. Narrow columns retain both in More.
                    if ui.available_size_before_wrap().x >= 48. {
                        self.layer_command_icon(
                            ui,
                            Icon::Up,
                            Command::MoveLayerUp,
                        );
                        self.layer_command_icon(
                            ui,
                            Icon::Down,
                            Command::MoveLayerDown,
                        );
                    }
                    if ui.available_size_before_wrap().x >= 24.
                        && ui.available_width() >= 216.
                    {
                        self.layer_command_icon(
                            ui,
                            Icon::Transfer,
                            Command::TransferLayerDown,
                        );
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    ui.menu_button(
                        RichText::new(Icon::More.glyph())
                            .size(14.)
                            .family(egui::FontFamily::Name("icons".into())),
                        |ui| {
                            ui.menu_button("새 레이어", |ui| {
                                for command in [
                                    Command::NewLayer,
                                    Command::NewVectorLayer,
                                    Command::NewTextLayer,
                                    Command::NewLayerFolder,
                                ] {
                                    self.command_menu_item(ui, command);
                                }
                                ui.separator();
                                self.solid_layer_creation_menu(ui);
                            });
                            ui.separator();
                            ui.horizontal(|ui| {
                                self.layer_command_icon(
                                    ui,
                                    Icon::Up,
                                    Command::MoveLayerUp,
                                );
                                self.layer_command_icon(
                                    ui,
                                    Icon::Down,
                                    Command::MoveLayerDown,
                                );
                                self.layer_command_icon(
                                    ui,
                                    Icon::Transfer,
                                    Command::TransferLayerDown,
                                );
                            });
                            self.layer_operations_menu(ui);
                            ui.separator();
                            self.command_menu_item(
                                ui,
                                Command::GroupLayersInFolder,
                            );
                            self.command_menu_item(
                                ui,
                                Command::UngroupLayerFolder,
                            );
                            ui.separator();
                            ui.menu_button("레이어 마스크", |ui| {
                                self.layer_mask_menu(ui)
                            });
                        },
                    )
                    .response
                    .on_hover_text("레이어 조작");
                    self.layer_command_icon(
                        ui,
                        Icon::NewLayer,
                        Command::NewLayer,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::Vector,
                        Command::NewVectorLayer,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::Text,
                        Command::NewTextLayer,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::Folder,
                        Command::NewLayerFolder,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::Copy,
                        Command::DuplicateLayer,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::Merge,
                        Command::MergeLayerDown,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::LayerMask,
                        Command::LayerMaskRevealAll,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::Trash,
                        Command::DeleteLayer,
                    );
                });
                ui.separator();
                let list_height =
                    body_height - (ui.cursor().top() - controls_top);
                self.layer_rows(ui, list_height);
            }
        }
    }
}

fn same_thumbnail_mask(
    a: &Option<parfait_core::LayerMask>,
    b: &Option<parfait_core::LayerMask>,
) -> bool {
    use parfait_core::MaskCoverage as M;
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => match (&a.coverage, &b.coverage) {
            (M::Uniform(a), M::Uniform(b)) => a == b,
            (M::Dense(a), M::Dense(b)) => std::sync::Arc::ptr_eq(a, b),
            _ => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Palette;

    #[test]
    fn paper_controls_and_commands_cannot_write_incompatible_metadata() {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new_with_paper(8, 5);
        app.select_layer(0);
        let before = app.documents.active_session.document.clone();
        let context = egui::Context::default();
        crate::theme::apply(&context);
        let frame = |app: &mut Parfait, events| {
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(320., 600.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.palette(ui, Palette::Layers, 400.),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let slider = context
            .data(|data| {
                data.get_temp::<(egui::Rect, f32)>(egui::Id::new(
                    "layer_opacity",
                ))
            })
            .unwrap()
            .0;
        for pressed in [true, false] {
            frame(
                &mut app,
                vec![
                    egui::Event::PointerMoved(slider.center()),
                    egui::Event::PointerButton {
                        pos: slider.center(),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        for command in [
            Command::LayerAlphaLock,
            Command::LayerClipping,
            Command::LayerReference,
            Command::LayerDraft,
            Command::DuplicateLayer,
            Command::MoveActiveLayerUp,
            Command::MoveActiveLayerToTop,
            Command::GroupLayersInFolder,
            Command::LayerDetails,
            Command::LayerMaskRevealAll,
        ] {
            assert!(
                app.command_disabled_reason(command).is_some(),
                "{command:?}"
            );
            app.execute_command(command, &context);
            assert!(
                app.documents.active_session.document.same_edit_state(&before),
                "{command:?}"
            );
            assert_eq!(
                app.documents.active_session.document.revision,
                before.revision
            );
            assert!(app.documents.active_session.document.validate());
        }
        app.set_layer_selection(3, 0);
        assert!(app.command_disabled_reason(Command::LayerDraft).is_some());
        assert!(app.command_disabled_reason(Command::LayerAlphaLock).is_some());
    }

    #[test]
    fn opacity_drag_from_existing_handle_is_one_undoable_edit() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(4, 4);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(320., 600.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.palette(ui, Palette::Layers, 400.),
            );
            output.textures_delta.clear();
            ctx.data(|data| {
                data.get_temp::<(egui::Rect, f32)>(egui::Id::new(
                    "layer_opacity",
                ))
            })
            .unwrap()
        };
        frame(&mut app, vec![]);
        let (slider, width) = frame(&mut app, vec![]);
        let start = egui::pos2(slider.left() + width - 2., slider.center().y);
        let end = start - egui::vec2(width * 0.5, 0.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![egui::Event::PointerMoved(start)]);
        frame(&mut app, vec![button(start, true)]);
        assert_eq!(app.documents.active_session.document.layers[1].opacity, 1.);
        frame(&mut app, vec![egui::Event::PointerMoved(end)]);
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(end + egui::vec2(8., 0.))],
        );
        frame(&mut app, vec![egui::Event::PointerMoved(end)]);
        frame(&mut app, vec![button(end, false)]);
        let changed = app.documents.active_session.document.layers[1].opacity;
        assert!(changed < 0.8);
        assert_eq!(app.documents.active_session.history.rows().count(), 2);
        app.undo();
        assert_eq!(app.documents.active_session.document.layers[1].opacity, 1.);
        app.redo();
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            changed
        );
        app.undo();
        frame(&mut app, vec![]);
        let revision = app.documents.active_session.document.revision;
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(start), button(start, true)],
        );
        frame(&mut app, vec![button(start, false)]);
        assert_eq!(app.documents.active_session.document.revision, revision);
        assert!(app.documents.active_session.history.can_redo());
    }

    #[test]
    fn palette_contents_fit_narrow_widths_without_changing_artwork() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(32, 24);
        app.documents.active_session.document.layers[1].name =
            "A layer with a very long name that must remain inside its row"
                .into();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.update_previews(&ctx);
        app.render_cache.texture = Some(ctx.load_texture(
            "palette_layout_fixture",
            egui::ColorImage::new([32, 24], vec![Color32::WHITE; 32 * 24]),
            egui::TextureOptions::NEAREST,
        ));
        for palette in [
            Palette::Brushes,
            Palette::Properties,
            Palette::Sizes,
            Palette::Color,
            Palette::Swatches,
            Palette::Sliders,
            Palette::QuickAccess,
            Palette::Alignment,
            Palette::WorkInfo,
            Palette::SubView,
            Palette::ToolSliders,
            Palette::LayerProperties,
            Palette::Navigator,
            Palette::Layers,
            Palette::History,
        ] {
            let large = matches!(palette, Palette::Navigator | Palette::Layers);
            for (width, font) in
                [180., 210., 260., 360.].map(|w| (w, 12.)).into_iter().chain(
                    [180., 210., 234., 260., 360.]
                        .map(|w| (w, 24.))
                        .into_iter()
                        .filter(|_| large),
                )
            {
                if app.options.font_size != font {
                    app.options.font_size = font;
                    app.apply_font_options(&ctx).unwrap();
                }
                let mut measured = egui::Rect::NOTHING;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(960., 900.),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        egui::CentralPanel::default().show(ui, |ui| {
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .id_salt((
                                        palette,
                                        width as u32,
                                        font as u32,
                                    ))
                                    .max_rect(egui::Rect::from_min_size(
                                        ui.cursor().min,
                                        egui::vec2(width, 800.),
                                    )),
                                |ui| {
                                    ui.set_width(width);
                                    app.palette(ui, palette, 190.);
                                    measured = ui.min_rect();
                                },
                            );
                        });
                    },
                );
                output.textures_delta.clear();
                assert!(
                    measured.width() <= width + 0.1,
                    "{palette:?}: width={width}, font={font}, content={measured:?}"
                );
                assert_eq!(app.documents.active_session.document, artwork);
                if palette == Palette::Layers {
                    let blend: egui::Rect = ctx
                        .data(|data| {
                            data.get_temp(egui::Id::new("layer_blend"))
                        })
                        .unwrap();
                    let (opacity, rail): (egui::Rect, f32) = ctx
                        .data(|data| {
                            data.get_temp(egui::Id::new("layer_opacity"))
                        })
                        .unwrap();
                    assert!(
                        (blend.center().y - opacity.center().y).abs() < 1.,
                        "{width} font={font} {blend:?} {opacity:?}"
                    );
                    assert!(blend.right() < opacity.left());
                    let arrow: egui::Rect = ctx
                        .data(|data| {
                            data.get_temp(egui::Id::new((
                                "opacity_arrow",
                                true,
                            )))
                        })
                        .unwrap();
                    assert!(measured.contains_rect(arrow) && rail >= 18.);
                    assert!(
                        arrow.left() > opacity.right()
                            && arrow.right() <= measured.left() + width
                    );
                    let clipping: egui::Rect = ctx
                        .data(|data| {
                            data.get_temp(egui::Id::new((
                                "layer_command",
                                Command::LayerClipping,
                            )))
                        })
                        .unwrap();
                    let reference: egui::Rect = ctx
                        .data(|data| {
                            data.get_temp(egui::Id::new((
                                "layer_command",
                                Command::LayerReference,
                            )))
                        })
                        .unwrap();
                    assert!(clipping.top() > opacity.bottom());
                    assert!(clipping.right() < reference.left());
                }
            }
            if matches!(palette, Palette::Color | Palette::Navigator) {
                let mut previous_height = 0.;
                for body_height in [120., 190., 300.] {
                    let mut measured = egui::Rect::NOTHING;
                    let mut output = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(960., 900.),
                            )),
                            ..Default::default()
                        },
                        |ui| {
                            egui::CentralPanel::default().show(ui, |ui| {
                                ui.scope_builder(
                                    egui::UiBuilder::new()
                                        .id_salt((
                                            "palette_height",
                                            palette,
                                            body_height as u32,
                                        ))
                                        .max_rect(egui::Rect::from_min_size(
                                            ui.cursor().min,
                                            egui::vec2(260., 800.),
                                        )),
                                    |ui| {
                                        ui.set_width(260.);
                                        app.palette(ui, palette, body_height);
                                        measured = ui.min_rect();
                                    },
                                );
                            });
                        },
                    );
                    output.textures_delta.clear();
                    assert!(
                        measured.height() > previous_height,
                        "{palette:?} did not follow the host height {body_height}"
                    );
                    previous_height = measured.height();
                    assert_eq!(app.documents.active_session.document, artwork);
                }
            }
        }
    }

    #[test]
    fn opacity_arrows_commit_single_steps_and_unchanged_display_preserves_redo()
    {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(8, 8);
        app.documents.active_session.document.layers[1].opacity = 0.33333334;
        let context = egui::Context::default();
        crate::theme::apply(&context);
        let render = |app: &mut Parfait, events| {
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(240., 500.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.palette(ui, crate::workspace::Palette::Layers, 400.),
            );
            output.textures_delta.clear();
        };
        for _ in 0..3 {
            render(&mut app, vec![]);
        }
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.33333334
        );
        let arrow: egui::Rect = context
            .data(|data| data.get_temp(egui::Id::new(("opacity_arrow", true))))
            .unwrap();
        let pointer = |pressed| egui::Event::PointerButton {
            pos: arrow.center(),
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        render(
            &mut app,
            vec![egui::Event::PointerMoved(arrow.center()), pointer(true)],
        );
        render(&mut app, vec![pointer(false)]);
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.34
        );
        assert_eq!(app.documents.active_session.history.rows().count(), 2);
        app.undo();
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.33333334
        );
        render(&mut app, vec![]);
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.33333334
        );
        assert!(app.documents.active_session.history.can_redo());
        app.redo();
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.34
        );
    }
}
