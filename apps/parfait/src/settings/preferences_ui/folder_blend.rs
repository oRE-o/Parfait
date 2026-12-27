use eframe::egui::{self, Color32, Rect, Sense, vec2};
use parfait_core::{BlendMode, Document};
use std::sync::LazyLock;

const BLUE: Color32 = Color32::from_rgb(83, 183, 238);
const GOLD: Color32 = Color32::from_rgb(255, 193, 63);

// Sample the same compositor as the canvas once, independently of the open drawing.
static OVERLAP: LazyLock<[Color32; 2]> = LazyLock::new(|| {
    let mut doc = Document::new(1, 1);
    doc.layers[0].pixels = BLUE.to_array().to_vec().into();
    doc.layers[1].pixels = GOLD.to_array().to_vec().into();
    doc.layers[1].blend_mode = BlendMode::Multiply;
    doc.group_layers_in_folder(2, "예시".into()).unwrap();
    [BlendMode::Normal, BlendMode::Through].map(|mode| {
        doc.layers[doc.active].blend_mode = mode;
        let pixel = doc.composite();
        Color32::from_rgb(pixel[0], pixel[1], pixel[2])
    })
});

pub(super) fn controls(ui: &mut egui::Ui, through: &mut bool) {
    let label = if ui.available_width()
        < ui.text_style_height(&egui::TextStyle::Button) * 15.
    {
        "새 폴더에 통과 모드 적용"
    } else {
        "레이어 폴더 작성 시 합성 모드를 통과로 하기"
    };
    let check = ui.checkbox(through, label);
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new("folder_check"), check.rect));
    check.on_hover_text("새 폴더와 새로 묶는 그룹에 적용합니다. 기존 폴더와 복제본은 원래 모드를 유지합니다.");
    ui.add_space(3.);
    ui.horizontal_wrapped(|ui| {
        for (pass, label) in [(false, "표준"), (true, "통과")] {
            let font = egui::TextStyle::Button.resolve(ui.style());
            let h = ui.text_style_height(&egui::TextStyle::Button).max(22.);
            let (rect, response) = ui.allocate_exact_size(
                vec2(75. + 2.5 * h, h + 12.),
                Sense::click(),
            );
            if response.clicked() {
                *through = pass;
            }
            let selected = *through == pass;
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    true,
                    selected,
                    label,
                )
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("folder_sample", pass)), rect)
            });
            let style = ui.style().interact_selectable(&response, selected);
            let p = ui.painter_at(rect);
            p.rect(
                rect,
                3.,
                style.weak_bg_fill,
                if selected {
                    egui::Stroke::new(1.5, ui.visuals().selection.stroke.color)
                } else {
                    style.bg_stroke
                },
                egui::StrokeKind::Inside,
            );
            let blue = Rect::from_min_size(
                rect.min + vec2(8., 10.),
                vec2(34., h - 4.),
            );
            let gold = blue.translate(vec2(18., -4.));
            p.rect_filled(blue, 1., BLUE);
            p.rect_filled(gold, 1., GOLD);
            p.rect_filled(blue.intersect(gold), 0., OVERLAP[pass as usize]);
            p.text(
                rect.left_center() + vec2(68., 0.),
                egui::Align2::LEFT_CENTER,
                label,
                font,
                style.fg_stroke.color,
            );
            response.on_hover_text(if pass {
                "통과 · Pass Through"
            } else {
                "표준 · Normal"
            });
        }
    });
    ui.weak(if *through {
        "통과에서는 폴더 안의 노란색이 폴더 밖의 파란색에도 곱해집니다."
    } else {
        "표준에서는 폴더 안에서만 곱하기가 적용되어 노란색이 그대로 보입니다."
    });
    let reset = ui.add_enabled(*through, egui::Button::new("기본값으로 복원"));
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new("folder_reset"), reset.rect));
    if reset.clicked() {
        *through = false;
    }
}

#[test]
fn folder_blend_samples_compare_isolated_and_pass_through() {
    assert_eq!(OVERLAP[0], GOLD);
    assert_eq!(OVERLAP[1], Color32::from_rgb(83, 139, 59));
}
