//! The same local reference is available before choosing files and inside a review.
use super::{Parfait, egui, widgets};
use crate::{settings::search, shortcuts::Command, ui_text};
use egui::{Key, RichText, Ui, vec2};
use widgets::Icon;

struct Entry {
    title: &'static str,
    aliases: &'static str,
    icon: Icon,
    text: [&'static str; 2],
}

const ENTRIES: &[Entry] = &[
    Entry {
        title: "ABR  ·  Photoshop",
        aliases: "포토샵 어도비 Adobe sampled brush",
        icon: Icon::Brush,
        text: [
            "v6·v10의 8비트 샘플 모양을 가져옵니다. 필압과 간격은 기본값을 쓰며 질감·이중 브러시·계산형 팁은 제외됩니다.",
            "Import 8-bit sampled shapes from v6 or v10. Pressure and spacing use defaults. Textures, dual and computed brushes are skipped.",
        ],
    },
    Entry {
        title: "SUT  ·  CLIP STUDIO PAINT",
        aliases: "클립 스튜디오 페인트 클튜 CSP 소재",
        icon: Icon::Import,
        text: [
            "SUT는 직접 읽을 수 없습니다. 원본 ABR이 있으면 선택하세요. 직접 만든 모양은 투명 PNG로 저장한 뒤 알파를 선택하세요.",
            "SUT files cannot be read directly. Choose the original ABR if available. For your own stamp, save a transparent PNG and select Alpha.",
        ],
    },
    Entry {
        title: "PNG · JPEG · BMP · TIFF · TGA · WebP",
        aliases: "이미지 사진 그림 JPG TIF Targa image stamp",
        icon: Icon::Raster,
        text: [
            "투명 배경은 알파, 흰 바탕의 선은 어두운 부분, 검은 바탕의 무늬는 밝은 부분을 고르세요. 현재 색으로 그립니다.",
            "Use Alpha on transparency, Dark for ink on white, or Light for marks on black. Paint with the current color.",
        ],
    },
    Entry {
        title: "APNG  ·  Animated PNG",
        aliases: "애니메이션 움직이는 그림 프레임 frames animation",
        icon: Icon::Raster,
        text: [
            ".apng나 움직이는 .png를 보조 도구에 놓으세요. 합성한 프레임마다 알파·명암을 고릅니다. 투명한 빈 프레임과 재생 정보는 제외됩니다. 최대 128장, 각 변 2048px, 채널당 8비트까지.",
            "Drop .apng or animated .png on Sub tools. Pick a mask per composited frame. Empty frames, timing and loops are skipped. Up to 128 frames, 2048 px per side and 8 bits per channel.",
        ],
    },
    Entry {
        title: "PBM · PGM · PPM · PAM · PNM",
        aliases: "Netpbm P1 P2 P3 P4 P5 P6 P7 회색조 흑백 마스크 grayscale mask",
        icon: Icon::Raster,
        text: [
            "파일당 한 장을 8비트 마스크로 읽습니다. 흰색이 불투명한 PGM은 밝은 부분을 선택하세요. PAM은 흑백·회색조·RGB와 알파를 지원합니다. 캔버스에 놓아도 브러시로 엽니다.",
            "One image per file, converted to an 8-bit mask. Choose Light for white-opaque PGM. PAM needs a named BW, gray or RGB tuple with optional alpha. Canvas drops also open as tips.",
        ],
    },
    Entry {
        title: "PSD · ORA · KRA",
        aliases: "Photoshop 포토샵 OpenRaster 오픈래스터 Krita 크리타",
        icon: Icon::Layers,
        text: [
            "저장된 통합 이미지 한 장에서 알파나 명암을 선택합니다. PSD는 RGB 8비트만 지원합니다. 통합 이미지가 없으면 PNG로 저장하세요.",
            "Choose alpha or brightness from the stored composite. PSD requires 8-bit RGB. Save as PNG if the composite is missing. Layers are skipped.",
        ],
    },
    Entry {
        title: "GBR · GIH  ·  GIMP",
        aliases: "김프 이미지 파이프 image pipe",
        icon: Icon::Pen,
        text: [
            "GBR v1·v2는 회색조나 RGBA 알파를 읽고 v2는 간격도 가져옵니다. GIH는 칸별로 등록하며 순환 규칙은 제외됩니다.",
            "GBR v1/v2 uses grayscale or RGBA alpha. V2 also imports spacing. GIH cells become separate tips without cycling.",
        ],
    },
    Entry {
        title: "VBR  ·  GIMP",
        aliases: "김프 매개변수 생성 브러시 generated parametric circle square diamond",
        icon: Icon::Brush,
        text: [
            "1.0·1.5의 원·사각형·마름모를 고정 이미지로 근사합니다. 크기와 간격을 환산하며 경도·회전·꼭짓점은 다시 편집할 수 없습니다. 필압은 기본값입니다.",
            "Approximate v1.0 and v1.5 shapes as fixed masks. Size and spacing are converted. Hardness, rotation and spikes are baked in. Pressure uses Parfait defaults.",
        ],
    },
    Entry {
        title: "PAT  ·  GIMP",
        aliases: "김프 Photoshop 포토샵 타일 패턴",
        icon: Icon::Grid,
        text: [
            "GIMP PAT v1 패턴 한 칸을 팁으로 씁니다. 반복 채우기는 지원하지 않습니다. Photoshop PAT는 타일을 PNG로 저장해 가져오세요.",
            "Use a single GIMP PAT v1 pattern tile without repeating. For Photoshop PAT, save the tile as PNG first.",
        ],
    },
    Entry {
        title: "BUNDLE · KPP  ·  Krita",
        aliases: "크리타 묶음 패턴",
        icon: Icon::Folder,
        text: [
            "묶음의 PNG·GBR·GIH 팁과 PNG·GIMP PAT 패턴을 읽습니다. KPP 설정은 제외됩니다. 모양만 옮기려면 PNG를 사용하세요.",
            "Bundles can contain PNG, GBR and GIH tips or PNG and GIMP PAT tiles. KPP settings are skipped. Use a PNG to transfer just the shape.",
        ],
    },
    Entry {
        title: "PBRUSH · ZIP  ·  Parfait",
        aliases: "파페 프리셋 설정 묶음 압축",
        icon: Icon::ExportBrushSet,
        text: [
            "PBRUSH는 필압, 간격, 도구 속성을 유지합니다. ZIP에는 여러 팁과 프리셋을 담을 수 있습니다. ORA·KRA·BUNDLE 등 중첩 압축은 따로 여세요.",
            "PBRUSH preserves pressure, spacing and tool properties. ZIP accepts mixed tips and presets. Open nested archives including ORA, KRA and BUNDLE separately.",
        ],
    },
    Entry {
        title: "파일 추가  ·  Add files",
        aliases: "추가 검토 실행 취소 append undo batch Ctrl+O Cmd+O",
        icon: Icon::FolderPlus,
        text: [
            "검토 목록에 파일을 놓거나 Ctrl/Cmd+O를 누릅니다. 기존 선택과 편집은 유지하고 새 팁은 체크하지 않습니다. 되돌리기는 마지막 묶음만 뺍니다. 격자 분할은 이미지 한 장을 따로 열어 사용하세요.",
            "Drop more files in the review or press Ctrl/Cmd+O. Existing checks and edits stay. New tips start unchecked. Undo removes only the last batch. Open a single image separately to split a sheet.",
        ],
    },
    Entry {
        title: "키보드  ·  Keyboard",
        aliases: "단축키 선택 취소 keyboard shortcuts keys F3 F4 F9 search grid list 격자 목록 획",
        icon: Icon::Keyboard,
        text: [
            "검색어를 띄어 쓰면 이름·형식·파일을 함께 찾습니다. ↑ ↓ 이동, Enter 선택, F3 선택만 보기, Shift+F3 결과 전체 선택·해제, F4 마스크 전환, F9 격자·목록, Ctrl/Cmd+P 모양·획, F7 등록·변환 전환, F6 다음 분류·형식, Shift+F6 이전, Ctrl/Cmd+Enter 진행, Esc 검색 지우기·취소.",
            "Combine name, format and file terms. ↑ ↓ move, Enter toggles, F3 shows checked tips, Shift+F3 toggles results, F4 cycles masks, F9 switches grid/list, Ctrl/Cmd+P switches tip/stroke, F7 switches import/convert, F6 or Shift+F6 changes group or format, Ctrl/Cmd+Enter proceeds and Esc clears or cancels.",
        ],
    },
    Entry {
        title: "F2  ·  이름·크기·간격  ·  Name, size and spacing",
        aliases: "편집 이름 변경 도장 연속 넓게 복원 rename edit stamp reset",
        icon: Icon::Rename,
        text: [
            "검토 중 연필을 누르거나 검색 결과에서 F2를 누르세요. 끝 모양과 획을 보며 크기와 간격을 바꿉니다. 적용 후 체크한 브러시만 추가됩니다.",
            "Click the pencil or press F2 on a search result. Preview the tip and stroke while adjusting size and spacing. Apply, then add the checked brushes.",
        ],
    },
    Entry {
        title: "Shift+F2  ·  선택 간격  ·  Batch spacing",
        aliases: "일괄 변경 복원 자 ruler reset",
        icon: Icon::Ruler,
        text: [
            "검토 목록에서 팁을 체크하고 검색 옆 자 아이콘을 누르세요. 숨긴 선택은 유지됩니다. PBRUSH는 따로 포함할 수 있고 처음 간격으로 각각 복원할 수 있습니다.",
            "Check tips and click the ruler beside search. Hidden selections keep their spacing. Opt in to include PBRUSH files or restore each tip’s initial spacing.",
        ],
    },
    Entry {
        title: "F5  ·  범위 선택  ·  Select in batches",
        aliases: "keyboard 단축키 대량 다음 이전 선택 한도 batch range pages",
        icon: Icon::Grid,
        text: [
            "한도를 넘는 목록은 F5로 다음 범위, Shift+F5로 이전 범위를 선택합니다. 숨긴 체크는 유지하고 남은 자리만큼 바꿉니다. Shift+F8로 원래 선택을 복원합니다. F3 선택만 보기에서는 범위 선택을 끕니다.",
            "Use F5 or Shift+F5 to select the next or previous batch. Hidden checks keep their slots. Shift+F8 restores your checks. Turn off Show selected (F3) to see batches.",
        ],
    },
    Entry {
        title: "F8  ·  한 항목만 선택  ·  Select only",
        aliases: "keyboard 단축키 우클릭 선택 복원 solo restore right click",
        icon: Icon::Check,
        text: [
            "팁을 우클릭하거나 검색 결과에서 F8을 누르면 숨긴 선택까지 해제하고 한 개만 남깁니다. 다른 팁을 F8로 비교한 뒤 Shift+F8 또는 선택 수 옆의 화살표로 처음 선택을 복원하세요.",
            "Right-click a tip or press F8 on a search result to keep only that tip, clearing hidden checks too. Try other tips, then restore your original checks with Shift+F8 or the undo arrow next to the count.",
        ],
    },
    Entry {
        title: "브러시 변환  ·  Convert tips",
        aliases: "등록 없이 파일 직접 저장 단일 F7 F6 single file convert without installing",
        icon: Icon::SaveAs,
        text: [
            "F7 또는 변환을 누르세요. 팁 1개는 단일 PBRUSH·GBR·PNG로, 최대 64개는 ZIP·GIH·PNG 시트로 저장합니다. 보관함이 가득 차면 변환으로 열립니다.",
            "Choose Convert (F7). Save one tip as PBRUSH, GBR or PNG, or up to 64 as a ZIP, GIH or PNG sheet. A full library opens in conversion mode.",
        ],
    },
    Entry {
        title: "GIH 내보내기  ·  Export GIH",
        aliases: "김프 브러시 묶음 순서 무작위 필압 GIMP image pipe random pressure incremental",
        icon: Icon::ExportBrushSet,
        text: [
            "브러시 묶음 내보내기에서 GIH를 고르세요. 이미지 팁의 순서와 전환 방식을 지정합니다. 필압 곡선과 색상은 저장되지 않습니다.",
            "Choose GIH in Export brush set. Order image tips and select incremental, random or pressure switching. Color and pressure curves are omitted.",
        ],
    },
    Entry {
        title: "PNG 시트 내보내기  ·  Export sheet",
        aliases: "묶음 저장 한장 내보내기 png sheet export",
        icon: Icon::ExportBrushSet,
        text: [
            "브러시 묶음 내보내기에서 PNG 시트를 선택하세요. 이미지 팁을 한 장에 모아 투명 또는 흰 배경으로 저장합니다. 설정은 PBRUSH로 옮기세요.",
            "Choose PNG sheet in Export brush set. Arrange image tips on a transparent or white background. Use PBRUSH to carry settings.",
        ],
    },
    Entry {
        title: "격자 분할  ·  Brush sheet",
        aliases: "브러시 시트 격자 나누기 행 열 여백 간격 grid split sprite margins gaps",
        icon: Icon::Grid,
        text: [
            "이미지 한 장을 열고 마스크를 고른 뒤 격자 분할에서 열과 행을 지정하세요. 여백과 칸 간격을 뺀 뒤 같은 크기로 최대 128칸까지 나눕니다. 빈 칸은 건너뜁니다.",
            "Open one image and choose its mask. Set margins and gaps in pixels, then split the sheet into up to 128 equal cells. Empty cells are skipped.",
        ],
    },
    Entry {
        title: "64 files  ·  128 MiB",
        aliases: "제한 용량 최대 한도 limit size slots",
        icon: Icon::Information,
        text: [
            "한 번에 파일 64개, 합계 128 MiB, 팁 128개까지 검토합니다. 개별 형식에는 추가 제한이 있습니다. 등록은 기본 브러시 포함 64개, 끝 모양은 최대 256px입니다.",
            "Review up to 64 files, 128 MiB total and 128 tips. Format limits also apply. The library holds 64 brushes including defaults. Tips are up to 256 px.",
        ],
    },
];

const DROP: Entry = Entry {
    title: "보조 도구  ·  Sub tools",
    aliases: "놓기 끌기 끌어놓기 드래그 드롭 drag drop canvas palette",
    icon: Icon::Move,
    text: [
        "이미지와 브러시를 함께 보조 도구 팔레트에 놓으면 한 번에 검토합니다. 캔버스에서 PNG·PSD 등은 그림으로, .apng와 Netpbm은 팁으로 열립니다.",
        "Drop images and brushes together on the Sub tools palette to review them as tips. Canvas drops open PNG and PSD as artwork, .apng and Netpbm as tips.",
    ],
};

#[derive(Default)]
pub(super) struct Guide {
    query: String,
    input: search::SearchInput,
    english: bool,
    focused: bool,
    navigated: bool,
    cursor: usize,
}

fn matches(entry: &Entry, query: &str) -> bool {
    let query = query.trim().trim_start_matches('.');
    if query.is_empty() {
        return true;
    }
    let source = ui_text::search_text(&format!(
        "{} {} {} {}",
        entry.title, entry.aliases, entry.text[0], entry.text[1]
    ));
    query.split_whitespace().all(|word| {
        source.contains(&ui_text::search_text(word.trim_start_matches('.')))
    })
}

fn toggle(ui: &Ui) -> bool {
    !egui::Popup::is_any_open(ui.ctx())
        && ui.input_mut(|input| {
            let mut toggle = false;
            input.events.retain(|event| {
                if let egui::Event::Key {
                    key: Key::F1,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } = event
                    && modifiers.is_none()
                {
                    toggle |= !repeat;
                    return false;
                }
                true
            });
            toggle
        })
}

pub(super) fn button(ui: &mut Ui, composing: bool) -> bool {
    let action = widgets::icon(
        ui,
        Icon::Guide,
        false,
        "브러시 형식 안내 · Brush formats · F1",
    );
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("tip-guide", "open")), action.rect)
    });
    action.clicked() || (!composing && toggle(ui))
}

#[derive(PartialEq)]
enum Action {
    Stay,
    Back,
    Pick,
    Tool(Command),
}

struct Tool {
    command: Command,
    label: [&'static str; 2],
    formats: &'static str,
    icon: Icon,
}

const TOOLS: &[Tool] = &[
    Tool {
        command: Command::ColorSet,
        label: ["색상표", "Swatches"],
        formats: "ACO RGB · ACT · GPL · JASC PAL · HEX",
        icon: Icon::Swatches,
    },
    Tool {
        command: Command::ShortcutPresets,
        label: ["단축키", "Shortcuts"],
        formats: ".pkeys",
        icon: Icon::ShortcutPresets,
    },
    Tool {
        command: Command::PreferencePresets,
        label: ["설정", "Preferences"],
        formats: ".pprefs",
        icon: Icon::PreferencePresets,
    },
    Tool {
        command: Command::EditPreferences,
        label: ["스킨", "Skin"],
        formats: ".pskin",
        icon: Icon::Palette,
    },
    Tool {
        command: Command::WorkspaceFiles,
        label: ["배치", "Layout"],
        formats: ".playout",
        icon: Icon::WorkspaceFiles,
    },
];

impl Tool {
    // Some command icons are vector artwork with no corresponding font glyph.
    fn button(&self, ui: &mut Ui, english: bool, reason: Option<&str>) -> bool {
        let label = self.label[english as usize];
        let font = egui::TextStyle::Button.resolve(ui.style());
        let color = if reason.is_none() {
            ui.visuals().text_color()
        } else {
            ui.visuals().weak_text_color()
        };
        let galley = ui.painter().layout_no_wrap(label.into(), font, color);
        let size = vec2(galley.size().x + 37., (galley.size().y + 7.).max(28.));
        let response = ui.add_enabled(
            reason.is_none(),
            egui::Button::new("").min_size(size),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                response.enabled(),
                format!("{label} · {}", self.formats),
            )
        });
        let mid = response.rect.left_center();
        let slot =
            egui::Rect::from_center_size(mid + vec2(15., 0.), vec2(21., 21.));
        widgets::paint_flat_icon(ui, slot, self.icon, false, 19.);
        let position = mid + vec2(29., -galley.size().y / 2.);
        ui.painter().galley(position, galley, color);
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("action_button", label)),
                response.rect,
            )
        });
        response
            .on_hover_text(self.formats)
            .on_disabled_hover_text(reason.unwrap_or_default())
            .clicked()
    }

    fn matches(&self, query: &str) -> bool {
        let haystack = ui_text::search_text(&format!(
            "{} {}",
            self.label.join(" "),
            self.formats
        ));
        query.split_whitespace().all(|word| {
            haystack
                .contains(&ui_text::search_text(word.trim_start_matches('.')))
        })
    }
}

impl Guide {
    pub(super) fn keyboard() -> Self {
        Self { query: "Keyboard".into(), ..Default::default() }
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        review: bool,
        blocked: Option<&str>,
        app: &Parfait,
    ) -> Action {
        let screen = ui.ctx().content_rect().size();
        let width = (screen.x - 44.).clamp(240., 598.);
        let line = ui.text_style_height(&egui::TextStyle::Body).max(18.);
        ui.set_width(width);
        ui.spacing_mut().item_spacing = vec2(6., 6.);
        let en = self.english;
        let text = |ko: &'static str, en_text: &'static str| {
            if en { en_text } else { ko }
        };
        ui.horizontal(|ui| {
            let (slot, _) =
                ui.allocate_exact_size(vec2(24., 24.), egui::Sense::hover());
            widgets::paint_flat_icon(ui, slot, Icon::Guide, true, 22.);
            ui.strong(if review {
                text("브러시 형식 안내", "Brush formats")
            } else {
                text("파일 형식·가져오기", "Import tools")
            });
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let language = ui
                        .button(text("EN", "한글"))
                        .on_hover_text("한국어 / English");
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("tip-guide", "language")),
                            language.rect,
                        )
                    });
                    if language.clicked() {
                        self.english = !en;
                    }
                },
            );
        });
        let id = egui::Id::new("brush-guide-query");
        let first = !self.focused;
        let before = self.query.clone();
        let nav = self.input.read(ui, id, &mut self.query, true);
        ui.horizontal(|ui| {
            let field = ui
                .add_sized(
                    [(ui.available_width() - 33.).max(70.), line + 7.],
                    egui::TextEdit::singleline(&mut self.query)
                        .id(id)
                        .char_limit(80)
                        .hint_text(text(
                            "형식·앱·설정 찾기",
                            "Format, app or setting",
                        )),
                )
                .on_hover_text("Ctrl/Cmd+F · ↑ ↓ · Esc");
            if !self.focused || nav.find {
                self.focused = true;
                search::select_all(&field, &self.query);
            }
            if widgets::icon(
                ui,
                Icon::Close,
                false,
                "검색어 지우기 · Clear search",
            )
            .clicked()
                && !self.input.composing
            {
                self.query.clear();
                field.request_focus();
            }
        });
        let results: Vec<_> = ENTRIES
            .iter()
            .chain((!self.query.trim().is_empty()).then_some(&DROP))
            .filter(|entry| matches(entry, &self.query))
            .collect();
        let reset = before != self.query || first || en != self.english;
        if reset {
            self.cursor = 0;
            self.navigated = false;
        }
        let step = nav.direction + isize::from(nav.enter);
        if step != 0 {
            if self.navigated {
                self.cursor = self
                    .cursor
                    .saturating_add_signed(step)
                    .min(results.len().saturating_sub(1));
            }
            self.navigated = true;
        }
        if nav.enter {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let mut action = Action::Stay;
        let tools: Vec<_> = TOOLS
            .iter()
            .filter(|t| !review && t.matches(&self.query))
            .collect();
        let tools_only = results.is_empty() && !tools.is_empty();
        let body = (screen.y - 4. * line - 130.).clamp(85., 405.);
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("brush-formats-list")
            .max_height(body)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if reset {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                if let Some(reason) = blocked {
                    ui.colored_label(ui.visuals().warn_fg_color, reason);
                }
                if !tools.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for tool in &tools {
                            let reason = if app.documents.is_empty() {
                                Some(text("그림을 먼저 열어 주세요.", "Open a drawing first."))
                            } else { app.command_disabled_reason(tool.command) };
                            if tool.button(ui, en, reason) {
                                action = Action::Tool(tool.command);
                            }
                        }
                    });
                    if !self.query.trim().is_empty() {
                        for tool in &tools {ui.label(tool.formats);}
                    }
                    ui.weak(text("색상표·설정·배치 파일은 한 번에 하나씩 이 창에 놓으세요.", "Drop one swatch, settings or layout file here at a time."));
                    ui.separator();
                }
                if self.query.trim().is_empty() {
                    let placement = if review {
                        text(
                            "검토로 돌아가면 선택이 유지됩니다. 목록에 파일을 더 놓아 새 팁을 추가할 수 있습니다.",
                            "Go back to your selection. Drop more files into the review to add tips.",
                        )
                    } else {
                        text(
                            "브러시와 이미지를 이 창이나 보조 도구에 함께 놓으세요. 캔버스에서 PNG·PSD 등은 그림으로, .apng와 Netpbm은 팁으로 열립니다.",
                            "Drop brushes and images together here or on Sub tools. On the canvas, PNG and PSD open as art. .apng and Netpbm open as tips.",
                        )
                    };
                    ui.add(egui::Label::new(placement).wrap());
                    ui.separator();
                }
                if results.is_empty() && tools.is_empty() {
                    ui.label(text(
                        "일치하는 항목이 없습니다. 확장자나 앱 이름으로 찾아보세요.",
                        "No matches. Try a file extension or an app name.",
                    ));
                }
                for (i, entry) in results.iter().enumerate() {
                    let current = self.navigated && i == self.cursor;
                    let response = ui.horizontal(|ui| {
                        let (slot, _) = ui.allocate_exact_size(
                            vec2(24., 24.), egui::Sense::hover(),
                        );
                        widgets::paint_flat_icon(ui, slot, entry.icon, current, 21.);
                        let mut title = RichText::new(entry.title).strong();
                        if current {
                            title = title
                                .background_color(ui.visuals().selection.bg_fill)
                                .color(ui.visuals().selection.stroke.color);
                        }
                        ui.add(egui::Label::new(title).wrap());
                    });
                    if current && step != 0 {
                        response.response.scroll_to_me(Some(egui::Align::Min));
                    }
                    ui.add(egui::Label::new(entry.text[en as usize]).wrap());
                    ui.separator();
                }
            });
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let label = match (review, en) {
                (true, true) => "Back",
                (true, false) => "검토로 돌아가기",
                (false, true) => "Close",
                (false, false) => "닫기",
            };
            if widgets::action_button(
                ui,
                label,
                if review { 160. } else { 80. },
            )
            .on_hover_text("Esc · F1")
            .clicked()
            {
                action = Action::Back;
            }
            if !review
                && !tools_only
                && widgets::labeled_action(
                    ui,
                    Icon::Import,
                    text("브러시 파일 선택…", "Brush files…"),
                    "브러시 가져오기 · Import brush tips",
                    true,
                    blocked.is_none(),
                )
                .on_disabled_hover_text(blocked.unwrap_or_default())
                .clicked()
            {
                action = Action::Pick;
            }
        });
        if !self.input.composing && toggle(ui) {
            action = Action::Back;
        }
        action
    }
}

impl Parfait {
    // Temporarily lift only the standalone, read-only guide. A guide above a
    // pending brush review never yields its modal to a different editor.
    pub(crate) fn with_format_hub_closed(&mut self, f: impl FnOnce(&mut Self)) {
        let guide = if self.tip_import.browsing_formats() {
            self.tip_import.guide.take()
        } else {
            None
        };
        f(self);
        if let Some(guide) = guide
            && !self.dialog_open()
        {
            self.tip_import.guide = Some(guide);
        }
    }

    pub(crate) fn open_brush_formats(&mut self, ctx: &egui::Context) {
        if self.brush_exchange_reason().is_none() {
            self.tip_import.guide = Some(Guide::default());
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }

    pub(super) fn brush_formats_ui(&mut self, ctx: &egui::Context) {
        let Some(mut guide) = self.tip_import.guide.take() else { return };
        let reviewing = self.tip_import.review.is_some();
        let blocked = (!reviewing).then(|| self.tip_import_reason()).flatten();
        let result = egui::Modal::new(egui::Id::new("brush-formats"))
            .show(ctx, |ui| guide.show(ui, reviewing, blocked, self));
        if result.inner == Action::Stay && !result.should_close() {
            self.tip_import.guide = Some(guide);
            return;
        }
        if let Some(review) = &mut self.tip_import.review {
            review.filter.refocus();
        }
        self.tabs.input_barrier = true;
        if let Action::Tool(command) = result.inner {
            ctx.memory_mut(|m| m.stop_text_input());
            if command == Command::EditPreferences {
                self.open_skin_settings(ctx);
            } else {
                self.execute_command(command, ctx);
            }
            if !self.dialog_open() {
                self.tip_import.guide = Some(guide);
            }
        } else if result.inner == Action::Pick {
            self.import_brushes(ctx);
            if !self.tip_import.is_open() {
                self.tip_import.guide = Some(guide);
            }
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bilingual_queries_cover_every_file_picker_extension_and_known_alternatives()
     {
        for (term, command) in [
            (".PKEYS", Command::ShortcutPresets),
            (".pskin", Command::EditPreferences),
            ("배치", Command::WorkspaceFiles),
            ("preferences", Command::PreferencePresets),
            ("JASC .PAL", Command::ColorSet),
        ] {
            assert_eq!(
                TOOLS
                    .iter()
                    .filter(|t| t.matches(term))
                    .map(|t| t.command)
                    .collect::<Vec<_>>(),
                vec![command]
            );
        }
        assert!(matches(&DROP, "drag drop"));
        assert!(matches(&DROP, "끌어놓기"));
        for term in crate::image_import::EXTENSIONS.iter().copied().chain([
            "pbm",
            "pgm",
            "ppm",
            "pam",
            "pnm",
            "Netpbm",
            "회색조",
            "abr",
            "apng",
            "프레임",
            "vbr",
            "parametric",
            "gbr",
            "gih",
            "pat",
            "pbrush",
            "zip",
            "psd",
            "bundle",
            "CSP",
            "클튜",
            "한도",
            "Keyboard",
            "append",
            "F4",
            "F2",
            "rename",
            "batch spacing",
            "brush sheet",
            "convert tips",
            "single file",
            "F7",
            "F8",
            "F5",
            "select in batches",
            "select only",
            "등록 없이",
            "export sheet",
            "export gih",
            "margins",
            "Photoshop .PAT",
            "pressure",
            "KPP",
            "SUT",
            "클립 스튜디오",
            "이미지",
            "OpenRaster",
        ]) {
            assert!(ENTRIES.iter().any(|row| matches(row, term)), "{term}");
        }
        assert!(
            !ENTRIES
                .iter()
                .any(|row| matches(row, "unsupported-search-nonsense"))
        );
    }
}
