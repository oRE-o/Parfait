use super::*;
use crate::shortcuts::search::Query;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum AssignmentFilter {
    #[default]
    All,
    Assigned,
    Unassigned,
    Changed,
    Custom,
}

impl AssignmentFilter {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "키 지정 전체",
            Self::Assigned => "지정된 명령",
            Self::Unassigned => "미지정 명령",
            Self::Changed => "저장 전 변경",
            Self::Custom => "기본값과 다름",
        }
    }
}

impl ShortcutEditor {
    #[cfg(test)]
    pub(super) fn filtered_commands(&self) -> Vec<Command> {
        self.results(&self.defaults)
    }

    pub(super) fn results(&self, saved: &Keymap) -> Vec<Command> {
        let query = Query::new(&self.query);
        self.draft
            .commands()
            .filter(|command| {
                if self
                    .category
                    .is_some_and(|category| category != command.category())
                {
                    return false;
                }
                let keys = self.draft.hint(*command);
                let include = match self.assignment {
                    AssignmentFilter::All => true,
                    AssignmentFilter::Assigned => !keys.is_empty(),
                    AssignmentFilter::Unassigned => keys.is_empty(),
                    AssignmentFilter::Changed => keys != saved.hint(*command),
                    AssignmentFilter::Custom => {
                        keys != self.defaults.hint(*command)
                    }
                };
                include && query.matches(*command, &self.draft)
            })
            .collect()
    }
}
