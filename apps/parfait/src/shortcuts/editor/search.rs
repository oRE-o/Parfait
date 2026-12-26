use super::*;
use crate::ui_text::search_text;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum AssignmentFilter {
    #[default]
    All,
    Assigned,
    Unassigned,
}

impl AssignmentFilter {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "키 지정 전체",
            Self::Assigned => "지정된 명령",
            Self::Unassigned => "미지정 명령",
        }
    }
}

fn key_query(value: &str) -> Vec<String> {
    let mut parts: Vec<_> = value
        .split('+')
        .map(|part| {
            match part {
                "cmd" | "command" => "primary",
                "ctrl" | "control" if cfg!(target_os = "macos") => "control",
                "ctrl" | "control" => "primary",
                "option" => "alt",
                _ => part,
            }
            .to_owned()
        })
        .collect();
    parts.sort_unstable();
    parts
}

impl ShortcutEditor {
    pub(super) fn filtered_commands(&self) -> Vec<Command> {
        let query = search_text(&self.query);
        let keys = key_query(&query);
        Command::ALL
            .iter()
            .copied()
            .filter(|command| {
                if self
                    .category
                    .is_some_and(|category| category != command.category())
                {
                    return false;
                }
                let assigned = self.draft.chords(*command).next().is_some();
                if matches!(self.assignment, AssignmentFilter::Assigned)
                    && !assigned
                    || matches!(self.assignment, AssignmentFilter::Unassigned)
                        && assigned
                {
                    return false;
                }
                command.matches_search(&query)
                    || self.draft.chords(*command).any(|chord| {
                        key_query(&search_text(&chord.label())) == keys
                    })
            })
            .collect()
    }
}
