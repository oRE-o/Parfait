use crate::color_settings::{hex, parse_hex};
use crate::{app::Parfait, shortcuts::Command, widgets};
use eframe::egui;
use parfait_core::Layer;
use std::sync::Arc;
mod editor;

const SNAPSHOT_LIMIT: u64 = 512 * 1024 * 1024;
fn name_budget(
    doc: &parfait_core::Document,
    index: usize,
    limit: u64,
) -> usize {
    parfait_storage::snapshot_size(doc)
        .and_then(|n| n.checked_sub(doc.layers[index].name.len() as u64))
        .and_then(|n| limit.checked_sub(n))
        .unwrap_or(0) as usize
}

pub(crate) struct LayerDetails {
    owner: crate::document_session::SessionKey,
    draft: Layer,
    revision: u64,
    focus: bool,
    composing: bool,
    needs_edit: bool,
    max_name_bytes: usize,
    alternate_budget: usize,
    original: Layer,
    original_color: Option<[u8; 3]>,
    original_truncated: bool,
    color_text: String,
    identity: (&'static str, widgets::Icon, String),
    generation: u64,
}

impl LayerDetails {
    fn restore(&mut self) {
        self.draft = self.original.clone();
        self.color_text = self.original_color.map(hex).unwrap_or_default();
        self.needs_edit = self.original_truncated;
        self.generation += 1;
        self.focus = true;
        self.composing = false;
    }

    fn name_limit(&self) -> usize {
        if self.color_text.is_empty() == self.original_color.is_none() {
            self.max_name_bytes
        } else {
            self.alternate_budget
        }
    }

    fn error(&self) -> Option<&'static str> {
        if self.draft.name.trim().is_empty() {
            Some("이름을 입력해 주세요.")
        } else if self.draft.name.chars().any(char::is_control) {
            Some("이름에 제어 문자를 사용할 수 없습니다.")
        } else if self.needs_edit || self.draft.name.chars().count() > 128 {
            Some("기존 이름이 128자를 넘습니다. 이름을 수정해 주세요.")
        } else if !self.draft.opacity.is_finite()
            || !(0.0..=1.0).contains(&self.draft.opacity)
        {
            Some("불투명도는 0부터 100% 사이의 숫자로 입력해 주세요.")
        } else if !self.color_text.is_empty()
            && parse_hex(&self.color_text).is_none()
        {
            Some("구분 색상은 6자리 HEX로 입력하거나 비워 주세요.")
        } else if self.draft.name.len() > self.name_limit() {
            Some("이름과 구분 색상이 작업 파일의 저장 한도를 넘습니다.")
        } else if self.draft.kind != parfait_core::LayerKind::Folder
            && self.draft.blend_mode == parfait_core::BlendMode::Through
        {
            Some("통과 합성은 폴더에서만 사용할 수 있습니다.")
        } else {
            None
        }
    }
}

impl Parfait {
    pub(crate) fn open_layer_details(&mut self) {
        if let Some(reason) =
            self.command_disabled_reason(Command::LayerDetails)
        {
            self.notice = Some(reason.into());
            return;
        }
        self.finish_layer_edit();
        let doc = &self.documents.active_session.document;
        let mut draft = doc.layers[doc.active].clone();
        let original_color = doc.layer_color(draft.id);
        let identity = crate::layers::layer_identity(doc, doc.active);
        // The first label can add a section header to the snapshot.
        // Compare both layouts once. Changing RGB does not change the size.
        let max_name_bytes = name_budget(doc, doc.active, SNAPSHOT_LIMIT);
        let mut alternate = doc.clone();
        alternate.set_layer_color(
            draft.id,
            original_color.is_none().then_some([0; 3]),
        );
        let alternate_budget =
            name_budget(&alternate, doc.active, SNAPSHOT_LIMIT);
        let needs_edit = draft.name.chars().nth(128).is_some();
        draft.name = draft.name.chars().take(128).collect();
        self.documents.active_session.layer_ui.details = Some(LayerDetails {
            owner: self.documents.active_session.key,
            original: draft.clone(),
            original_color,
            identity,
            original_truncated: needs_edit,
            alternate_budget,
            color_text: original_color.map(hex).unwrap_or_default(),
            generation: 0,
            draft,
            revision: self.documents.active_session.document.revision,
            focus: true,
            composing: false,
            needs_edit,
            max_name_bytes,
        });
    }

    pub(crate) fn layer_details_ui(&mut self, ctx: &egui::Context) {
        if self.error.is_some() {
            return;
        }
        let Some(dialog) = &self.documents.active_session.layer_ui.details
        else {
            return;
        };
        let target =
            self.documents.active_session.document.layer_index(dialog.draft.id);
        if self.documents.active_session.key != dialog.owner
            || self.documents.active_session.document.revision
                != dialog.revision
            || target.is_none_or(|index| {
                !Arc::ptr_eq(
                    &dialog.draft.pixels,
                    &self.documents.active_session.document.layers[index]
                        .pixels,
                )
            })
        {
            self.documents.active_session.layer_ui.details = None;
            self.notice =
                Some("대상 레이어가 변경되어 설정을 취소했습니다.".into());
            return;
        }
        let target = target.unwrap();
        let clipping_allowed =
            self.documents.active_session.document.layers[target].clipped
                || self
                    .documents
                    .active_session
                    .document
                    .layer_clipping_base_below(target, 0)
                    .is_some();
        let session_key = self.documents.active_session.key;
        let dialog =
            self.documents.active_session.layer_ui.details.as_mut().unwrap();
        let first_frame = dialog.focus;
        let was_composing = dialog.composing;
        let mut ime_event = false;
        ctx.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit {
                        text, ..
                    }) => {
                        dialog.composing = !text.is_empty();
                        ime_event = true;
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                        dialog.composing = false;
                        ime_event = true;
                    }
                    _ => {}
                }
            }
        });
        let owns_keyboard = ctx.egui_wants_keyboard_input();
        let shortcut = !first_frame
            && !ime_event
            && !was_composing
            && !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
            });
        let modal = egui::Modal::new(egui::Id::new((
            "layer_details_modal",
            session_key,
        )))
        .show(ctx, |ui| dialog.editor(ui, clipping_allowed));
        let mut confirm = modal.inner.confirm;
        let mut cancel = modal.inner.cancel;
        #[cfg(test)]
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("layer_details_bounds"),
                modal.response.rect,
            )
        });
        if modal.is_top_modal
            && !modal.any_popup_open
            && !egui::Popup::is_any_open(ctx)
            && !was_composing
            && !dialog.composing
        {
            cancel |= ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
            if !first_frame && !ime_event {
                confirm |= shortcut
                    || (!owns_keyboard
                        && !ctx.egui_wants_keyboard_input()
                        && ctx.input(|i| {
                            i.events.iter().any(|event| {
                                matches!(
                                    event,
                                    egui::Event::Key {
                                        key: egui::Key::Enter,
                                        pressed: true,
                                        repeat: false,
                                        modifiers,
                                        ..
                                    } if modifiers.is_none()
                                )
                            })
                        }));
            }
        }
        if cancel {
            self.documents.active_session.layer_ui.details = None;
        } else if confirm
            && !dialog.composing
            && !ime_event
            && !was_composing
            && dialog.error().is_none()
            && (!dialog.draft.clipped || clipping_allowed)
        {
            let dialog =
                self.documents.active_session.layer_ui.details.take().unwrap();
            self.edit_named("Layer details", |document| {
                document.set_layer_color(
                    dialog.draft.id,
                    parse_hex(&dialog.color_text),
                );
                let target = &mut document.layers[target];
                target.name = dialog.draft.name;
                target.opacity = dialog.draft.opacity;
                target.blend_mode = dialog.draft.blend_mode;
                target.visible = dialog.draft.visible;
                target.locked = dialog.draft.locked;
                target.alpha_locked = dialog.draft.alpha_locked;
                target.clipped = dialog.draft.clipped;
                target.reference = dialog.draft.reference;
                target.draft = dialog.draft.draft;
            });
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod through_tests;
