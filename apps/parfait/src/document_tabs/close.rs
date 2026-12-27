use super::*;
use crate::widgets::{self, Icon};
impl Parfait {
    pub(crate) fn tab_close_dialog_open(&self) -> bool {
        self.tabs.close_prompt.is_some() || self.tabs.close_after_save.is_some()
    }
    pub(crate) fn request_tab_close(&mut self, id: DocumentId) -> bool {
        if self.tab_switch_blocked() {
            return false;
        }
        let dirty = self
            .documents
            .get(id)
            .is_some_and(|s| s.modified() && !s.pristine());
        if dirty
            && !self.source_saves.pending.contains_key(&id)
            && !self
                .source_saves
                .prompts
                .iter()
                .any(|p| p.request.key.document_id == id.bytes())
        {
            self.tabs.close_prompt = Some(id);
            return false;
        }
        self.close_document_tab(id)
    }
    fn save_closing_canvas(&mut self, id: DocumentId, ctx: &egui::Context) {
        if !self.activate_document(id, true) {
            self.tabs.close_prompt = Some(id);
            return;
        }
        let key = self.documents.active_session.key;
        self.save_project(false, ctx);
        if self.source_saves.pending.contains_key(&id)
            || self
                .source_saves
                .prompts
                .iter()
                .any(|p| p.request.key.document_id == id.bytes())
        {
            self.tabs.close_after_save = Some(key);
        } else if self.documents.get(id).is_some_and(|s| !s.modified()) {
            self.close_document_tab(id);
        } else {
            self.tabs.close_prompt = Some(id);
        }
    }
    pub(crate) fn tab_close_prompt_ui(&mut self, ctx: &egui::Context) {
        if let Some(key) = self.tabs.close_after_save {
            if self.documents.get_by_key(key).is_none() {
                self.tabs.close_after_save = None;
                return;
            }
            let busy = self.source_saves.pending.contains_key(&key.document_id);
            let prompt =
                self.source_saves.prompts.iter().any(|p| {
                    p.request.key.document_id == key.document_id.bytes()
                });
            if !busy && !prompt {
                self.tabs.close_after_save = None;
                if self.documents.get_by_key(key).is_some_and(|s| !s.modified())
                    && self.error.is_none()
                {
                    self.close_document_tab(key.document_id);
                } else {
                    self.tabs.close_prompt = Some(key.document_id);
                }
            } else {
                if !prompt {
                    egui::Modal::new(egui::Id::new("closing_canvas_save"))
                        .show(ctx, |ui| {
                            ui.set_width((ctx.content_rect().width()-48.).clamp(1.,360.));
                            let session=self.documents.get_by_key(key).unwrap();
                            ui.add(egui::Label::new(egui::RichText::new(session.title()).strong()).truncate());
                            ui.label("저장이 끝나면 이 그림을 닫습니다.");
                            ui.weak("닫기를 취소해도 파일 저장은 계속됩니다.");
                            if widgets::labeled_action(ui,Icon::Undo,"닫기 취소","저장은 계속하고 탭을 유지합니다 · Keep open · Esc",false,true).clicked() {
                                self.tabs.close_after_save = None;
                            }
                        });
                    if ctx.input_mut(|i| {
                        i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                    }) {
                        self.tabs.close_after_save = None;
                    }
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
                return;
            }
        }
        let Some(id) = self.tabs.close_prompt.take() else {
            return;
        };
        let Some(session) = self.documents.get(id) else {
            return;
        };
        let title = session.title();
        let mut choice = None;
        let response = egui::Modal::new(egui::Id::new("close_canvas_prompt"))
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width()-48.).clamp(1.,390.));
                ui.heading("변경 내용을 저장할까요?");
                ui.separator();
                let name=title.replace(char::is_control, " ");
                ui.add(egui::Label::new(egui::RichText::new(&name).strong()).truncate()).on_hover_text(&name);
                if let Some(path)=&session.project {
                    let path=crate::ui_text::display_name(&path.to_string_lossy()).replace(char::is_control, " ");
                    ui.add(egui::Label::new(egui::RichText::new(&path).weak()).truncate()).on_hover_text(path);
                    ui.label("저장하지 않고 닫으면 마지막 저장 이후의 변경 내용이 사라집니다.");
                } else {
                    ui.label("아직 파일로 저장하지 않은 그림입니다. 저장하지 않고 닫으면 그림이 사라집니다.");
                }
                ui.separator();
                let actions=[
                    (Icon::Save, "저장하고 닫기", "저장에 성공하면 이 그림을 닫습니다 · Save and close"),
                    (Icon::Close, "저장 안 함", "변경 내용을 버리고 이 그림만 닫습니다 · Discard changes"),
                    (Icon::Undo, "취소", "그림을 계속 편집합니다 · Cancel · Esc"),
                ];
                ui.horizontal_wrapped(|ui| {
                    for (i,(icon,label,hint)) in actions.into_iter().enumerate() {
                        let button = widgets::labeled_action(ui,icon,label,hint,i==0,true);
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("close_canvas_choice", i)),
                                button.rect,
                            )
                        });
                        if button.clicked() {
                            choice = Some(i);
                        }
                    }
                });
            });
        if response.is_top_modal
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            choice = Some(2);
        }
        if choice.is_some() {
            self.tabs.input_barrier = true;
        }
        match choice {
            Some(0) => self.save_closing_canvas(id, ctx),
            Some(1) => {
                if !self.close_document_tab_checked(id, true) {
                    self.tabs.close_prompt = Some(id);
                }
            }
            Some(2) => {}
            _ => self.tabs.close_prompt = Some(id),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(410., 520.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        out.textures_delta.clear();
    }
    fn click(app: &mut Parfait, ctx: &egui::Context, index: usize) {
        let p = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "close_canvas_choice",
                    index,
                )))
            })
            .unwrap()
            .center();
        for pressed in [true, false] {
            frame(
                app,
                ctx,
                vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    }
    #[test]
    fn close_choice_cancel_retains_pixels_and_explicit_discard_closes_only_target()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        app.documents.active_session.document = Document::new(4, 4);
        let a = app.documents.active_id().unwrap();
        let mut doc = Document::new(4, 4);
        doc.layers[1].pixels =
            std::sync::Arc::new([80, 100, 120, 255].repeat(16));
        let b = app.new_document_tab(doc).unwrap();
        app.documents.get_mut(b).unwrap().document.name =
            "그림 이름이 긴 경우 ".repeat(40);
        let before = app.documents.get(b).unwrap().document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        assert!(!app.request_tab_close(b));
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        let buttons: Vec<_> = (0..3usize)
            .map(|i| {
                ctx.data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new((
                        "close_canvas_choice",
                        i,
                    )))
                })
                .unwrap()
            })
            .collect();
        assert!(
            buttons.iter().all(|r| ctx.content_rect().contains_rect(*r)),
            "{buttons:?}"
        );
        assert!(buttons.windows(2).all(|pair| !pair[0].intersects(pair[1])));
        click(&mut app, &ctx, 2);
        assert_eq!(app.documents.get(b).unwrap().document, before);
        assert!(!app.tab_close_dialog_open());
        app.request_tab_close(b);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        click(&mut app, &ctx, 1);
        assert!(app.documents.get(b).is_none());
        assert!(app.documents.get(a).is_some());
        assert!(!app.tab_close_dialog_open());
    }
    #[test]
    fn cancel_close_keeps_the_inflight_save_and_document() {
        let dir = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_document_tabs(dir.path().join("profile")).unwrap();
        app.edit_named("New", |d| *d = Document::new(7, 11));
        let path = dir.path().join("working.parfait");
        app.save_project_to(path.clone()).unwrap();
        let id = app.documents.active_id().unwrap();
        app.edit_named("Opacity", |d| d.layers[1].opacity = 0.75);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.save_closing_canvas(id, &ctx);
        assert!(app.tabs.close_after_save.is_some());
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ui| app.tab_close_prompt_ui(ui.ctx()),
        );
        output.textures_delta.clear();
        assert!(!app.tab_close_dialog_open());
        assert!(app.source_saves.pending.contains_key(&id));
        app.wait_source_saves().unwrap();
        assert_eq!(app.documents.active_id(), Some(id));
        let loaded = parfait_storage::Store::open_read_only(&path)
            .unwrap()
            .load()
            .unwrap()
            .unwrap();
        assert_eq!(loaded.document.layers[1].opacity, 0.75);
        assert!(!app.documents.active_session.modified());
    }

    #[test]
    fn save_then_close_waits_for_success_and_reopens_exact_original() {
        let dir = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_document_tabs(dir.path().join("recovery")).unwrap();
        app.documents.active_session.document = Document::new(4, 4);
        app.edit_named("Fill", |d| {
            d.edit_layer_pixels(
                1,
                parfait_core::PixelEdit::Fill([70, 90, 130, 255]),
            );
        });
        let id = app.documents.active_id().unwrap();
        let path = dir.path().join("saved.parfait");
        app.save_project_to(path.clone()).unwrap();
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !app.source_saves.pending.is_empty() {
            app.poll_source_saves();
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        app.edit_named("Invert", |d| {
            d.edit_layer_pixels(1, parfait_core::PixelEdit::Invert);
        });
        let expected = app.documents.active_session.document.composite();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.request_tab_close(id);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        click(&mut app, &ctx, 0);
        while !app.documents.is_empty() {
            frame(&mut app, &ctx, vec![]);
            assert!(app.error.is_none(), "{:?}", app.error);
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(
            parfait_storage::Store::open_read_only(&path)
                .unwrap()
                .load()
                .unwrap()
                .unwrap()
                .document
                .composite(),
            expected
        );
    }
}
