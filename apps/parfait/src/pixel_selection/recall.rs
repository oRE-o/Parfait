//! One shared, runtime-only deselected mask per document, independent of Undo.
use parfait_core::{BufferCensus, Document, MaskCoverage};

pub(crate) struct SelectionState {
    width: u32,
    height: u32,
    coverage: Option<MaskCoverage>,
}

impl SelectionState {
    pub(crate) fn capture(document: &Document) -> Self {
        Self {
            width: document.width,
            height: document.height,
            coverage: document.selection.clone(),
        }
    }
}

#[derive(Default)]
pub(crate) struct SelectionRecall {
    saved: Option<SelectionState>,
}

impl SelectionRecall {
    pub(crate) fn observe(&mut self, before: SelectionState, after: &Document) {
        if (before.width, before.height) != (after.width, after.height) {
            self.saved = None;
        } else if after.selection.is_none() && before.coverage.is_some() {
            self.saved = Some(before);
        }
    }

    pub(crate) fn coverage(
        &self,
        document: &Document,
    ) -> Option<&MaskCoverage> {
        self.saved.as_ref().and_then(|saved| {
            ((saved.width, saved.height) == (document.width, document.height))
                .then_some(saved.coverage.as_ref())
                .flatten()
        })
    }

    pub(crate) fn add_buffers(&self, census: &mut BufferCensus) {
        if let Some(SelectionState {
            coverage: Some(MaskCoverage::Dense(buffer)),
            ..
        }) = &self.saved
        {
            census.add_buffer(buffer);
        }
    }
}

#[cfg(test)]
mod tests;
