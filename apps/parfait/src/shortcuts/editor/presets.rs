//! Preview additive tool bindings in the shortcut draft. The active keymap
//! changes only when the enclosing editor is saved.
use super::*;
use crate::menus::menu_label;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Layout {
    Parfait,
    Clip,
    Photoshop,
}

impl Layout {
    fn choices(self, defaults: &Keymap) -> Vec<(Command, Key)> {
        use Command::*;
        use Key::*;
        if self == Self::Parfait {
            return Command::ALL
                .iter()
                .copied()
                .filter(|cmd| cmd.is_tool())
                .flat_map(|cmd| {
                    defaults.chords(cmd).map(move |chord| (cmd, chord.key))
                })
                .collect();
        }
        let mut keys = match self {
            Self::Clip => vec![
                (ToolInk, P),
                (ToolSketch, P),
                (ToolPaint, B),
                (ToolAirbrush, B),
                (ToolBlend, J),
                (ToolMoveLayer, K),
                (ToolObject, O),
                (ToolZoomIn, Slash),
                (ToolLasso, M),
                (ToolPolylineSelect, M),
                (ToolLine, U),
            ],
            Self::Photoshop => vec![
                (ToolMoveLayer, V),
                (ToolSketch, B),
                (ToolPaint, B),
                (ToolZoomIn, Z),
                (ToolLasso, L),
                (ToolPolylineSelect, L),
                (ToolLine, U),
            ],
            Self::Parfait => unreachable!(),
        };
        keys.extend([
            (ToolRotate, R),
            (ToolHand, H),
            (ToolPicker, I),
            (ToolEraser, E),
            (ToolRectangleSelect, M),
            (ToolEllipseSelect, M),
            (ToolAutoAll, W),
            (ToolFillAll, G),
            (ToolLinearGradient, G),
            (ToolRectangle, U),
            (ToolEllipse, U),
            (ToolText, T),
        ]);
        keys
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Free,
    Cycle,
    Present,
    Conflict(Command),
    Full,
}
impl State {
    fn available(self) -> bool {
        matches!(self, Self::Free | Self::Cycle)
    }
}

struct Row {
    command: Command,
    chord: Chord,
    state: State,
    selected: bool,
    description: String,
}

impl Row {
    fn new(command: Command, key: Key, map: &Keymap) -> Self {
        let chord = Chord::new(key, false, false, false);
        let owners: Vec<_> = map.owners(chord).collect();
        let (state, description) = if owners.contains(&command) {
            (State::Present, "지정됨".into())
        } else if let Some(&other) = owners
            .iter()
            .find(|c| !c.is_tool() || **c == Command::ColorSettings)
        {
            (State::Conflict(other), format!("사용 중 · {}", menu_label(other)))
        } else if map.chords(command).count() >= 4 {
            (State::Full, "4개 지정됨".into())
        } else if owners.is_empty() {
            (State::Free, "미지정".into())
        } else {
            let other = owners
                .iter()
                .copied()
                .map(|cmd| map.label(cmd))
                .collect::<Vec<_>>()
                .join(", ");
            (State::Cycle, format!("순환 · {other}"))
        };
        Self {
            command,
            chord,
            state,
            selected: state == State::Free,
            description,
        }
    }
}

pub(super) struct Preview {
    layout: Layout,
    rows: Vec<Row>,
    changes_only: bool,
    error: Option<String>,
}

impl Preview {
    pub(super) fn new(map: &Keymap, defaults: &Keymap) -> Self {
        let mut preview = Self {
            layout: Layout::Parfait,
            rows: vec![],
            changes_only: true,
            error: None,
        };
        preview.refresh(map, defaults);
        preview
    }
    fn refresh(&mut self, map: &Keymap, defaults: &Keymap) {
        self.rows = self
            .layout
            .choices(defaults)
            .into_iter()
            .map(|(cmd, key)| Row::new(cmd, key, map))
            .collect();
        self.changes_only = self.rows.iter().any(|r| r.state != State::Present);
        self.error = None;
    }

    fn apply(&self, editor: &mut ShortcutEditor) -> Result<(), String> {
        let mut next = editor.draft.clone();
        for row in
            self.rows.iter().filter(|r| r.selected && r.state.available())
        {
            next.assign(row.command, None, row.chord, false)
                .map_err(|e| e.label().to_string())?;
        }
        let before = editor.snapshot();
        editor.draft = next;
        editor.remember(before);
        editor.message = None;
        Ok(())
    }

    fn row(ui: &mut egui::Ui, row: &mut Row) -> Option<Command> {
        let mut edit = None;
        let font = ui.text_style_height(&egui::TextStyle::Button);
        let stacked = ui.available_width() < font * 20.;
        let key = row.chord.label();
        let label = menu_label(row.command);
        let detail = format!("{label} · {key}\n{}", row.description);
        ui.horizontal(|ui| {
            let selectable = row.state.available();
            let check = ui.add_enabled(
                selectable,
                egui::Checkbox::without_text(&mut row.selected),
            );
            check.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Checkbox,
                    selectable,
                    row.selected,
                    &detail,
                )
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("preset_check", row.command)),
                    check.rect,
                )
            });
            let width = ui.available_width();
            let title = |ui: &mut egui::Ui, row: &mut Row| {
                ui.add_sized(
                    [font * 1.7, font + 4.],
                    egui::Label::new(
                        egui::RichText::new(&key)
                            .strong()
                            .color(ui.visuals().selection.stroke.color),
                    ),
                );
                let width =
                    if stacked { ui.available_width() } else { width * 0.49 };
                let button = egui::Button::new(label).frame(false).truncate();
                if ui
                    .add_sized([width, font + 4.], button)
                    .on_hover_text(&detail)
                    .clicked()
                    && selectable
                {
                    row.selected = !row.selected;
                }
            };
            let status = |ui: &mut egui::Ui, row: &Row| {
                let target = match row.state {
                    State::Conflict(owner) => Some(owner),
                    State::Full => Some(row.command),
                    _ => None,
                };
                if let Some(cmd) = target {
                    let link = ui
                        .add(egui::Button::new(&row.description).truncate())
                        .on_hover_text(format!(
                            "{detail}\n묶음 선택을 취소하고 현재 지정으로 이동"
                        ));
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("preset_conflict", row.command)),
                            link.rect,
                        )
                    });
                    if link.clicked() {
                        return Some(cmd);
                    }
                } else {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&row.description).weak(),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&detail);
                }
                None
            };
            if stacked {
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.horizontal(|ui| title(ui, row));
                    edit = status(ui, row);
                });
            } else {
                title(ui, row);
                edit = status(ui, row);
            }
        });
        edit
    }

    fn header(
        &mut self,
        ui: &mut egui::Ui,
        editor: &ShortcutEditor,
        line: f32,
    ) {
        let width = ui.available_width();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            let tabs = [
                ("Parfait", Layout::Parfait, 0.31),
                ("CSP", Layout::Clip, 0.24),
                ("Photoshop", Layout::Photoshop, 0.45),
            ];
            for (name, layout, fraction) in tabs {
                let button =
                    egui::Button::selectable(self.layout == layout, name)
                        .truncate();
                let tab =
                    ui.add_sized([(width - 8.) * fraction, line + 6.], button);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("preset_tab", name)), tab.rect)
                });
                if tab.clicked() && self.layout != layout {
                    self.layout = layout;
                    self.refresh(&editor.draft, &editor.defaults);
                }
            }
        });
        ui.weak("기존 키는 유지합니다. 같은 키에 여러 도구를 추가하면 누를 때마다 순환합니다.");
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.changes_only, "지정됨 숨기기");
            let mut available =
                self.rows.iter().filter(|r| r.state.available()).peekable();
            let any = available.peek().is_some();
            let all = any && available.all(|r| r.selected);
            let label = if all { "선택 해제" } else { "모두 선택" };
            if ui.add_enabled(any, egui::Button::new(label)).clicked() {
                for row in &mut self.rows {
                    row.selected = !all && row.state.available();
                }
            }
        });
        if let Some(err) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, err);
        }
    }

    // Keep the browser and search state of the parent editor intact.
    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        editor: &mut ShortcutEditor,
        enabled: bool,
    ) -> bool {
        if enabled
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, Key::Escape)
            })
        {
            return true;
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 40.).clamp(240., 650.);
        let height = (screen.height() - 84.).clamp(290., 570.);
        let mut open = true;
        let mut cancel = false;
        let mut accept = false;
        let mut edit = None;
        let window = egui::Window::new("도구 단축키 묶음")
            .open(&mut open)
            .enabled(enabled)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                screen.center() - egui::vec2(width, height + 40.) * 0.5,
            )
            .constrain_to(screen.shrink(6.));
        window.show(ctx, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 4.;
            let top = ui.cursor().top();
            let line = ui.text_style_height(&egui::TextStyle::Button).max(20.);
            self.header(ui,editor,line);
            ui.separator();
            let remaining = (height - (ui.cursor().top()-top) - line*2. - 34.).max(75.);
            let scroll = egui::ScrollArea::vertical()
                .id_salt(("tool_choices",self.layout,self.changes_only))
                .auto_shrink([false,false])
                .max_height(remaining);
            scroll.show(ui, |ui| {
                let mut empty=true;
                for row in &mut self.rows {
                    if self.changes_only && row.state == State::Present {
                        continue;
                    }
                    empty=false;
                    let action=ui.push_id((self.layout,row.command),|ui|Self::row(ui,row));
                    if let Some(cmd) = action.inner {
                        edit=Some((cmd,row.chord));
                    }
                    ui.separator();
                }
                if empty {
                    ui.weak("모든 키가 이미 지정되어 있습니다.");
                }
            });
            let count=self.rows.iter().filter(|r|r.selected).count();
            let conflicts=self.rows.iter().filter(|r|matches!(r.state,State::Conflict(_)|State::Full)).count();
            let status = format!("선택 {count}개 · 충돌 {conflicts}개");
            ui.add(egui::Label::new(status).truncate());
            widgets::action_row(ui,|ui|{
                let w=((width-6.)/2.).min(175.);
                let hint="단축키 초안에 추가합니다. 적용 후 닫기를 눌러야 저장됩니다.";
                accept = ui.add_enabled_ui(count>0,|ui|{
                    widgets::action_button(ui,"선택 추가",w).on_hover_text(hint).clicked()
                }).inner;
                cancel=widgets::action_button(ui,"돌아가기",w).clicked();
            });
            if enabled && count>0 && ctx.input_mut(|i|i.consume_key(egui::Modifiers::COMMAND, Key::Enter)) {
                accept=true;
            }
        });
        if !open || cancel {
            return true;
        }
        if let Some((command, chord)) = edit {
            editor.category = None;
            editor.assignment = AssignmentFilter::All;
            editor.query = menu_label(command).to_owned();
            editor.selected = command;
            editor.slot = editor
                .draft
                .chords(command)
                .position(|c| c == chord)
                .unwrap_or(0);
            editor.message = None;
            return true;
        }
        if accept {
            match self.apply(editor) {
                Ok(()) => return true,
                Err(err) => self.error = Some(err),
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Command::*;

    fn plain(key: Key) -> Chord {
        Chord::new(key, false, false, false)
    }

    #[test]
    fn preset_additions_skip_conflicts_and_full_slots_and_preserve_paste() {
        let mut map = Keymap::default();
        for key in [Key::F6, Key::F7, Key::F8, Key::F9] {
            map.assign(ToolRotate, None, plain(key), false).unwrap();
        }
        let mut editor = ShortcutEditor::new(&map);
        let mut preview = Preview::new(&map, &editor.defaults);
        preview.layout = Layout::Photoshop;
        preview.refresh(&map, &editor.defaults);
        let row = |command| {
            preview.rows.iter().find(|r| r.command == command).unwrap()
        };
        assert!(
            row(ToolMoveLayer).selected
                && row(ToolMoveLayer).state == State::Free
        );
        assert!(
            row(ToolSketch).state == State::Cycle && !row(ToolSketch).selected
        );
        assert!(row(ToolPaint).state == State::Present);
        assert!(row(ToolRotate).state == State::Full);
        assert!(row(ToolText).state == State::Conflict(CycleTools));
        preview.apply(&mut editor).unwrap();
        let draft = &editor.draft;
        assert!(draft.validate());
        assert_eq!(draft.resolve(plain(Key::T), None), Some(CycleTools));
        assert_eq!(draft.resolve(plain(Key::V), None), Some(ToolMoveLayer));
        assert_eq!(
            draft.resolve(Chord::new(Key::V, true, false, false), None),
            None
        );
        assert_eq!(
            draft.resolve(Chord::new(Key::V, false, true, false), None),
            Some(FlipVertical)
        );
        assert_eq!(draft.hint(ToolSketch), "K");
        assert_eq!(draft.hint(ToolRotate), map.hint(ToolRotate));
    }

    #[test]
    fn preset_restores_unassigned_defaults_without_changing_custom_owners() {
        let defaults = Keymap::default();
        let mut map = defaults.clone();
        map.remove(ToolRectangleSelect, plain(Key::M));
        map.remove(ToolEllipseSelect, plain(Key::M));
        map.assign(Undo, None, plain(Key::L), true).unwrap();
        let mut editor = ShortcutEditor::new(&map);
        let preview = Preview::new(&map, &defaults);
        preview.apply(&mut editor).unwrap();
        assert_eq!(editor.draft.resolve(plain(Key::L), None), Some(Undo));
        assert_eq!(
            editor.draft.resolve(plain(Key::M), None),
            Some(ToolRectangleSelect)
        );
        assert_eq!(
            editor.draft.resolve(plain(Key::M), Some(ToolRectangleSelect)),
            Some(ToolEllipseSelect)
        );
        assert!(editor.draft.validate());
    }
}
