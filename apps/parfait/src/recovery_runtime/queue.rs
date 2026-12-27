//! A pending entry is still an open session record, even when hidden this run.
use super::{Parfait, RestoreItem};
use crate::{
    file_dialog::GuardedDialog,
    ui_text::display_name,
    widgets::{self, Icon},
};
use eframe::egui;

pub(super) const TAB_LIMIT: &str =
    "Tab limit reached; preserved for later restoration";

#[derive(Clone, Copy)]
enum Action {
    Retry,
    Locate,
    Skip,
}

impl Parfait {
    pub(crate) fn recovery_items_ui(&mut self, ui: &mut egui::Ui) {
        let Some(runtime) = &self.recovery_runtime else {
            return;
        };
        let items = &runtime.pending_restore;
        if items.is_empty() {
            return;
        }
        let mut chosen = None;
        let can_open = !self.tab_switch_blocked()
            && self.tabs.pending.is_empty()
            && self.documents.tab_order.len() < self.documents.max_tabs;
        let height = (ui.ctx().content_rect().height() * 0.34).clamp(90., 260.);
        let header = egui::CollapsingHeader::new(format!(
            "복구 대기 · {}건",
            items.len()
        ))
        .id_salt("recovery_waiting")
        .default_open(self.documents.is_empty())
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("pending_recovery_list")
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (index, item) in items.iter().enumerate() {
                        if index > 0 {
                            ui.separator();
                        }
                        let id = item.record.document_id;
                        let action =
                            ui.push_id(id, |ui| row(ui, item, can_open)).inner;
                        if let Some(action) = action {
                            chosen = Some((id, action));
                        }
                    }
                });
        })
        .header_response
        .on_hover_text("복구를 기다리는 그림 · Pending recovery");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("recovery", "header")), header.rect)
        });
        let _ = header;
        let Some((id, action)) = chosen else {
            return;
        };
        match action {
            Action::Retry => self.retry_recovery_item(id, None),
            Action::Locate => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("원본 그림 찾기 · Locate original")
                    .add_filter("Parfait project", &["parfait"])
                    .guarded(ui.ctx())
                    .pick_file()
                {
                    self.retry_recovery_item(id, Some(path));
                }
            }
            Action::Skip => {
                self.recovery_runtime
                    .as_mut()
                    .unwrap()
                    .pending_restore
                    .retain(|item| item.record.document_id != id);
            }
        }
        ui.ctx().request_repaint();
    }
}

fn identity(item: &RestoreItem) -> (String, String) {
    let hex = parfait_storage::document_hex(item.record.document_id);
    // Never query a missing volume just to show a file name.
    if let Some(path) =
        item.record.source_path.as_ref().and_then(|p| p.decode().ok())
        && let Some(name) = path.file_name()
    {
        return (
            display_name(&name.to_string_lossy())
                .replace(char::is_control, " "),
            format!(
                "{}\nID · {hex}",
                display_name(&path.to_string_lossy())
                    .replace(char::is_control, " ")
            ),
        );
    }
    (format!("복구 그림 · {}", &hex[..8]), format!("ID · {hex}"))
}

fn reason(item: &RestoreItem, can_open: bool) -> &'static str {
    match item.error.as_str() {
        TAB_LIMIT if can_open => "빈 탭이 생겼습니다. 복구를 다시 시도하세요.",
        TAB_LIMIT => {
            "열 수 있는 그림 수를 초과했습니다. 다른 탭을 닫아 주세요."
        }
        "Open drawings exceed the logical pixel budget"
        | "Open drawings exceed the retained pixel budget" => {
            "메모리가 부족합니다. 다른 그림을 닫고 다시 시도하세요."
        }
        "Source contains no valid snapshot" => {
            "원본에 읽을 수 있는 그림이 없습니다."
        }
        _ if item.record.source_path.is_none() => {
            "복구본을 읽을 수 없습니다. 저장한 원본이 있으면 선택하세요."
        }
        _ => "복구본과 원본을 열 수 없습니다. 원본 위치를 확인하세요.",
    }
}

fn row(
    ui: &mut egui::Ui,
    item: &RestoreItem,
    can_open: bool,
) -> Option<Action> {
    let (name, detail) = identity(item);
    ui.add(egui::Label::new(egui::RichText::new(name).strong()).truncate())
        .on_hover_text(detail);
    ui.add(egui::Label::new(reason(item, can_open)).wrap())
        .on_hover_text(&item.error);
    let mut chosen = None;
    let choices = [
        (
            Action::Retry,
            Icon::Refresh,
            "다시 시도",
            "이 그림의 복구를 다시 시도합니다 · Retry recovery",
        ),
        (
            Action::Locate,
            Icon::Folder,
            "원본 찾기…",
            "저장한 Parfait 원본을 선택합니다 · Locate original",
        ),
        (
            Action::Skip,
            Icon::EyeSlash,
            "이번만 건너뛰기",
            "기록을 지우지 않고 다음 실행 때 다시 복구합니다 · Skip for this run",
        ),
    ];
    ui.horizontal_wrapped(|ui| {
        for (action, icon, label, tip) in choices {
            let button = widgets::labeled_action(
                ui, icon, label, tip, matches!(action, Action::Retry),
                can_open || matches!(action, Action::Skip),
            ).on_disabled_hover_text(
                "다른 탭을 닫거나 진행 중인 작업을 마치세요 · Finish opening or close another tab",
            );
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(("recovery", label)), button.rect));
            if button.clicked() {
                chosen = Some(action);
            }
        }
    });
    chosen
}

#[cfg(test)]
pub(super) mod tests;
