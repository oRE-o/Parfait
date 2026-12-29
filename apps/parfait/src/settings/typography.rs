use super::Options;
use crate::{file_dialog::GuardedDialog, theme::DEFAULT_UI_FONT_SIZE, widgets};
use eframe::egui;

pub(super) fn controls(ui: &mut egui::Ui, options: &mut Options) {
    ui.strong("인터페이스 글꼴");
    if let Some(path) = &options.font_path {
        let name =
            path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
        ui.add(egui::Label::new(name.as_ref()).truncate())
            .on_hover_text(path.display().to_string());
    } else {
        ui.label("Pretendard");
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button("글꼴 파일 선택…").on_hover_text("TTF · OTF").clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("OpenType", &["ttf", "otf"])
                .guarded(ui.ctx())
                .pick_file()
        {
            options.font_path = Some(path);
        }
        if ui
            .add_enabled(
                options.font_path.is_some(),
                egui::Button::new("기본 글꼴로 복원"),
            )
            .clicked()
        {
            options.font_path = None;
        }
    });
    ui.separator();
    widgets::numeric_slider(
        ui,
        &mut options.font_size,
        8. ..=24.,
        "UI 글꼴 크기",
        1,
        " pt",
    );
    ui.horizontal_wrapped(|ui| {
        for size in [DEFAULT_UI_FONT_SIZE, 12., 14., 18.] {
            let prefix =
                if size == DEFAULT_UI_FONT_SIZE { "기본 " } else { "" };
            let response = ui.selectable_label(
                options.font_size == size,
                format!("{prefix}{size} pt"),
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("font_preset", size as u8)),
                    response.rect,
                )
            });
            if response.clicked() {
                options.font_size = size;
            }
        }
    });
    egui::Frame::group(ui.style()).fill(ui.visuals().extreme_bg_color).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.weak("크기 미리보기");
            ui.add_sized(
                [ui.available_width(), 36.],
                egui::Label::new(
                    egui::RichText::new("둥근 펜  ·  Brush  123")
                        .size(options.font_size),
                )
                .truncate(),
            );
        },
    );
    ui.weak(
        "확인을 누르면 화면에 적용됩니다. 그림 속 글자는 그대로 유지됩니다.",
    );
}
