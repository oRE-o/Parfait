use crate::{app::Parfait, document_session::SessionKey, shortcuts::Command};
use eframe::egui;

pub(crate) const APPLY_LABEL: &str = "퀵 마스크 확정";
const GUIDE: &str = "펜으로 선택 영역을 칠하고 지우개로 지웁니다. 선택 메뉴의 퀵 마스크를 다시 누르거나 레이어 팔레트에서 확정합니다. 저장하면 선택 범위로 변환합니다. 취소하면 시작 전 선택으로 돌아갑니다.";

impl Parfait {
    /// Derived from the active document, never a global dismissible notice.
    /// History, deletion, saves and tab changes therefore need no hint cleanup.
    pub(crate) fn quick_mask_context_hint(
        &self,
    ) -> Option<(&'static str, &'static str)> {
        let session = self
            .documents
            .active_key()
            .and_then(|key| self.documents.get_by_key(key))?;
        let doc = &session.document;
        doc.quick_mask.as_ref()?;
        if !doc.is_quick_mask_layer(doc.active) {
            return Some((
                "퀵 마스크 · 다른 레이어 편집 중",
                "현재 선택한 레이어를 편집합니다. 임시 영역을 다시 칠하려면 레이어 팔레트의 퀵 마스크를 눌러 돌아가세요. 선택 메뉴에서도 확정하거나 취소할 수 있습니다.",
            ));
        }
        if self.has_pending_region_edit_for(session.key) {
            return Some((
                "퀵 마스크 · 영역 계산 중",
                "영역 계산이 끝나면 선택으로 확정하거나 저장할 수 있습니다. 레이어 팔레트의 취소로 임시 편집과 계산을 취소할 수 있습니다.",
            ));
        }
        if !doc.layer_ancestors_unlocked(doc.active) {
            return Some((
                "퀵 마스크 · 잠금 상태",
                "퀵 마스크 또는 상위 폴더의 잠금을 해제하면 영역을 다시 칠할 수 있습니다. 현재 영역은 확정하거나 취소할 수 있습니다.",
            ));
        }
        if !doc.layer_ancestors_allow_edit(doc.active) {
            return Some((
                "퀵 마스크 · 표시 꺼짐",
                "퀵 마스크 또는 상위 폴더의 눈 아이콘을 켜면 영역을 표시하고 편집할 수 있습니다. 숨긴 영역도 확정하거나 취소할 수 있습니다.",
            ));
        }
        Some(("퀵 마스크 · 펜/지우개로 영역 편집", GUIDE))
    }
    pub(crate) fn quick_mask_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        if self.documents.is_empty() {
            return Some("그림을 먼저 열어 주세요.");
        }
        if self.dialog_open()
            || self.workspace.has_drag()
            || self.workspace.resizing
            || self.documents.active_session.editing.stroke.is_some()
            || self.documents.active_session.layer_ui.list.owns_pointer()
            || self.tools.drag.is_some()
            || self.has_polyline_selection()
        {
            return Some(
                "현재 그리기·선택 초안·대화상자·팔레트 이동을 마쳐 주세요.",
            );
        }
        let doc = &self.documents.active_session.document;
        if command != Command::CancelQuickMask
            && self
                .has_pending_region_edit_for(self.documents.active_session.key)
        {
            return Some("영역 계산을 마친 뒤 퀵 마스크를 전환해 주세요.");
        }
        if doc.quick_mask.is_some() {
            return None;
        }
        if command == Command::CancelQuickMask {
            return Some("편집 중인 퀵 마스크가 없습니다.");
        }
        if let Some(reason) = doc.quick_mask_creation_reason() {
            return Some(reason);
        }
        let growth = u64::from(doc.width) * u64::from(doc.height);
        if self.documents.logical_bytes().saturating_add(growth)
            > self.documents.logical_limit
        {
            return Some("퀵 마스크가 열린 그림의 메모리 한도를 초과합니다.");
        }
        let mut proposed = doc.clone();
        proposed.begin_quick_mask();
        if parfait_storage::snapshot_size(&proposed)
            .is_none_or(|n| n > 512 * 1024 * 1024)
        {
            return Some(
                "퀵 마스크의 선택 범위가 저장 파일 한도를 초과합니다.",
            );
        }
        None
    }
    fn sync_quick_mask_layer(&mut self, target: SessionKey) {
        let Some(session) = self.documents.get_by_key_mut(target) else {
            return;
        };
        session.reset_layer_selection_view();
        let active = session.document.active;
        session.editing.mask_target = session.document.layers[active]
            .kind
            .is_selection()
            .then_some(session.document.layers[active].id);
        session.editing.mask_overlay = None;
        session.reveal_layer(active);
    }
    pub(crate) fn execute_quick_mask(&mut self, command: Command) {
        if let Some(reason) = self.quick_mask_reason(command) {
            self.notice = Some(reason.into());
            return;
        }
        let target = self.documents.active_key().unwrap();
        let entering =
            self.documents.active_session.document.quick_mask.is_none();
        let cancel = command == Command::CancelQuickMask;
        let label = if entering {
            Command::QuickMask.label()
        } else if cancel {
            Command::CancelQuickMask.label()
        } else {
            APPLY_LABEL
        };
        self.edit_named_for(target, label, |doc| {
            if entering {
                doc.begin_quick_mask();
            } else {
                doc.finish_quick_mask(!cancel);
            }
        });
        if self.documents.active_session.document.quick_mask.is_some()
            != entering
        {
            return;
        }
        self.sync_quick_mask_layer(target);
    }
    /// Source saves can target a background tab. Convert only that captured
    /// session, after path/admission checks and before taking its save snapshot.
    pub(crate) fn finish_quick_mask_for_save(
        &mut self,
        target: SessionKey,
    ) -> anyhow::Result<()> {
        let session = self
            .documents
            .get_by_key(target)
            .ok_or_else(|| anyhow::anyhow!("그림이 이미 닫혔습니다."))?;
        if session.document.quick_mask.is_none() {
            return Ok(());
        }
        anyhow::ensure!(
            !self.has_pending_region_edit_for(target),
            "영역 계산을 마친 뒤 저장해 주세요. 퀵 마스크는 계속 편집할 수 있습니다."
        );
        self.edit_named_for(target, APPLY_LABEL, |doc| {
            doc.finish_quick_mask(true);
        });
        anyhow::ensure!(
            self.documents
                .get_by_key(target)
                .is_some_and(|s| s.document.quick_mask.is_none()),
            "퀵 마스크를 확정하지 못해 저장하지 않았습니다."
        );
        self.sync_quick_mask_layer(target);
        Ok(())
    }
    pub(crate) fn quick_mask_controls(&mut self, ui: &mut egui::Ui) {
        let doc = &self.documents.active_session.document;
        let Some(id) = doc.quick_mask.as_ref().map(|q| q.layer()) else {
            return;
        };
        let selected = doc.layers[doc.active].id == id;
        ui.horizontal(|ui| {
            if ui
                .selectable_label(selected, "퀵 마스크")
                .on_hover_text(
                    "임시 영역 편집으로 돌아가기 · 레이어 색상으로 표시색 변경\n펜으로 선택 영역을 칠하고 지우개로 지웁니다. 확정하거나 저장하면 선택 범위로 변환하고, 취소하면 시작 전 선택으로 돌아갑니다.",
                )
                .clicked()
                && let Some(index) =
                    self.documents.active_session.document.layer_index(id)
            {
                self.select_layer_target(index, true);
                self.reveal_layer(index);
            }
            for (command, label, tip) in [
                (Command::QuickMask, "확정", "칠한 영역을 선택 범위로 확정"),
                (
                    Command::CancelQuickMask,
                    "취소",
                    "퀵 마스크를 취소하고 처음 선택 범위로 복원",
                ),
            ] {
                let reason = self.quick_mask_reason(command);
                let response = ui.add_enabled(
                    reason.is_none(),
                    egui::Button::new(label).small(),
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("quick_mask_control", command)),
                        response.rect,
                    )
                });
                if response.clicked() {
                    self.execute_quick_mask(command);
                }
                response.on_hover_text(reason.unwrap_or(tip));
            }
        });
        ui.separator();
    }
}

#[cfg(test)]
mod tests;
