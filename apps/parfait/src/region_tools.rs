//! A single cancellable region calculation; never publish across edit owners.
use crate::{
    app::Parfait,
    tools::{ToolDrag, ToolKind},
};
use eframe::egui;
use parfait_core::{
    Document, EditStateId, GeometricSelection, LayerId, SampleSource,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};

#[derive(Default)]
pub(crate) struct RegionTools {
    pending: Option<Request>,
    job: Option<Job>,
    ready: Option<Document>,
    input_pass: Option<(u64, u64)>,
    poll_frame: Option<u64>,
}

#[derive(Clone)]
struct Request {
    gesture: ToolDrag,
    state: EditStateId,
    layer: LayerId,
    mask: Option<LayerId>,
    tool: Option<u64>,
    navigation: u8,
    tolerance: f32,
    area_scaling: i16,
    area_scaling_shape: parfait_core::SelectionShape,
    gap_radius: u8,
    fill_narrow_areas: bool,
    contiguous: bool,
    anti_alias: bool,
    selection_antialias: parfait_core::SelectionAntialias,
    color: [u8; 3],
    opacity: f32,
    erase: bool,
}
struct Job {
    request: Request,
    source: Document,
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<Result<Option<Document>, &'static str>>>,
    reservation: u64,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
impl Request {
    fn geometry(&self) -> Option<GeometricSelection<'_>> {
        geometry(&self.gesture)
    }
    fn matches(&self, app: &Parfait) -> bool {
        if app.documents.active_key() != Some(self.gesture.owner)
            || app.dialog_open()
        {
            return false;
        }
        let session = &app.documents.active_session;
        session.document.revision == self.gesture.revision
            && session.history.state_id() == self.state
            && session.document.layers[session.document.active].id == self.layer
            && session.editing.mask_target == self.mask
            && session.editing.stroke.is_none()
            && session.editing.layer_edit.is_none()
            && !session.layer_ui.list.owns_pointer()
            && session.history.pending_before().is_none()
            && app.tools.active_id == self.tool
            && app.navigation_tool == self.navigation
            && app.tools.drag.is_none()
    }
    fn calculate(
        &self,
        source: &Document,
        stop: impl Fn() -> bool,
    ) -> Result<Option<Document>, &'static str> {
        let sample = match self.gesture.kind {
            ToolKind::AutoLayer | ToolKind::FillLayer => SampleSource::Active,
            ToolKind::AutoReference | ToolKind::FillReference => {
                SampleSource::Reference
            }
            _ => SampleSource::Composite,
        };
        let geometric = self.geometry();
        let Some(mut coverage) = (if let Some(geometry) = geometric {
            parfait_core::geometric_selection_with_antialias_cancellable(
                [source.width, source.height],
                geometry,
                self.selection_antialias,
                &stop,
            )
        } else {
            source.region_at_with_options_cancellable(
                self.gesture.start.x as u32,
                self.gesture.start.y as u32,
                parfait_core::RegionOptions {
                    tolerance: self.tolerance,
                    contiguous: self.contiguous,
                    source: sample,
                    gap_radius: self.gap_radius,
                    fill_narrow_areas: self.fill_narrow_areas,
                    anti_alias: self.anti_alias,
                },
                &stop,
            )
        }) else {
            return if stop() {
                Ok(None)
            } else {
                Err(if geometric.is_some() {
                    "선택 범위를 계산하지 못했습니다."
                } else if self.contiguous && self.gap_radius > 0 {
                    "틈 닫기 반경을 줄이거나 영역 안쪽을 눌러 주세요."
                } else {
                    "영역을 계산하지 못했습니다."
                })
            };
        };
        if stop() {
            return Ok(None);
        }
        if geometric.is_none() && self.area_scaling != 0 {
            use parfait_core::SelectionEdit;
            let radius = u32::from(self.area_scaling.unsigned_abs());
            let edit = if self.area_scaling > 0 {
                SelectionEdit::Expand { radius, shape: self.area_scaling_shape }
            } else {
                SelectionEdit::Shrink {
                    radius,
                    shape: self.area_scaling_shape,
                    preserve_edges: true,
                }
            };
            let Some(scaled) = coverage.edited_cancellable(
                [source.width, source.height],
                edit,
                &stop,
            ) else {
                return if stop() {
                    Ok(None)
                } else {
                    Err("영역의 크기를 조절하지 못했습니다.")
                };
            };
            coverage = scaled;
        }
        let mut work = source.clone();
        let changed = if self.gesture.kind.is_selection() {
            work.combine_selection_cancellable(
                coverage,
                self.gesture.mode,
                &stop,
            )
        } else if work.layers[work.active].kind.is_selection() {
            work.fill_selection_layer_cancellable(
                &coverage,
                self.opacity,
                self.erase,
                &stop,
            )
        } else {
            work.paint_tool_cancellable(
                Some(&coverage),
                self.color,
                None,
                None,
                self.opacity,
                self.erase,
                &stop,
            )
        };
        Ok((changed && !stop()).then_some(work))
    }
}

fn geometry(gesture: &ToolDrag) -> Option<GeometricSelection<'_>> {
    let start = [gesture.start.x, gesture.start.y];
    let end = [gesture.end.x, gesture.end.y];
    match gesture.kind {
        ToolKind::RectangleSelect => {
            Some(GeometricSelection::Rectangle { start, end })
        }
        ToolKind::EllipseSelect => {
            Some(GeometricSelection::Ellipse { start, end })
        }
        ToolKind::Lasso | ToolKind::PolylineSelect => {
            Some(GeometricSelection::Polygon(&gesture.points))
        }
        _ => None,
    }
}

impl Parfait {
    pub(crate) fn region_tools_busy(&self) -> bool {
        self.region_tools.job.is_some() || self.region_tools.pending.is_some()
    }
    pub(crate) fn region_tool_source(&self) -> Option<&Document> {
        self.region_tools.job.as_ref().map(|job| &job.source)
    }
    pub(crate) fn region_tool_ready(&self) -> Option<&Document> {
        self.region_tools.ready.as_ref()
    }
    pub(crate) fn region_tool_reservation(&self) -> u64 {
        self.region_tools.job.as_ref().map_or(0, |job| job.reservation)
    }
    pub(crate) fn cancel_region_tools(&mut self) {
        self.region_tools.pending = None;
        if let Some(job) = &self.region_tools.job {
            job.cancel.store(true, Ordering::Release);
        }
    }
    pub(crate) fn cancel_region_tools_for(
        &mut self,
        owner: crate::document_session::SessionKey,
    ) {
        if self
            .region_tools
            .pending
            .as_ref()
            .is_some_and(|r| r.gesture.owner == owner)
        {
            self.region_tools.pending = None;
        }
        if let Some(job) = &self.region_tools.job
            && job.request.gesture.owner == owner
        {
            job.cancel.store(true, Ordering::Release);
        }
    }
    pub(crate) fn has_pending_region_edit_for(
        &self,
        owner: crate::document_session::SessionKey,
    ) -> bool {
        self.region_tools
            .pending
            .as_ref()
            .is_some_and(|r| r.gesture.owner == owner)
            || self.region_tools.job.as_ref().is_some_and(|j| {
                j.request.gesture.owner == owner
                    && !j.cancel.load(Ordering::Acquire)
            })
    }
    pub(crate) fn has_pending_region_edit(&self) -> bool {
        self.region_tools
            .pending
            .as_ref()
            .is_some_and(|request| request.matches(self))
            || self.region_tools.job.as_ref().is_some_and(|job| {
                !job.cancel.load(Ordering::Acquire) && job.request.matches(self)
            })
    }
    pub(crate) fn undo_pending_region(&mut self) -> bool {
        let pending = self.has_pending_region_edit();
        if pending {
            self.cancel_region_tools();
        }
        pending
    }
    pub(crate) fn queue_region_tool(
        &mut self,
        gesture: ToolDrag,
        ctx: &egui::Context,
    ) {
        let pass = (ctx.cumulative_frame_nr(), ctx.cumulative_pass_nr());
        if self
            .region_tools
            .input_pass
            .is_some_and(|old| old.0 == pass.0 && old.1 != pass.1)
        {
            return;
        }
        self.region_tools.input_pass = Some(pass);
        self.finish_stroke();
        self.finish_layer_edit();
        let session = &self.documents.active_session;
        let doc = &session.document;
        let valid = geometry(&gesture).map_or_else(
            || {
                gesture.start.x.is_finite()
                    && gesture.start.y.is_finite()
                    && gesture.start.x >= 0.
                    && gesture.start.y >= 0.
                    && gesture.start.x < doc.width as f32
                    && gesture.start.y < doc.height as f32
            },
            GeometricSelection::is_valid,
        );
        if !doc.validate() || !valid {
            return;
        }
        let request = Request {
            gesture,
            state: session.history.state_id(),
            layer: doc.layers[doc.active].id,
            mask: session.editing.mask_target,
            tool: self.tools.active_id,
            navigation: self.navigation_tool,
            tolerance: self.tools.tolerance,
            area_scaling: self.tools.area_scaling.round() as i16,
            area_scaling_shape: self.tools.area_scaling_mode.shape(),
            gap_radius: self.tools.gap_closing.round() as u8,
            fill_narrow_areas: self.tools.fill_narrow_areas,
            contiguous: self.tools.contiguous,
            anti_alias: self.tools.anti_alias,
            selection_antialias: self.tools.selection_antialias,
            color: self.brush.color,
            opacity: self.tools.opacity,
            erase: self.tools.color_slot == 2,
        };
        if !request.matches(self) {
            return;
        }
        self.cancel_region_tools();
        // One latest click, without another document snapshot or another thread.
        self.region_tools.pending = Some(request);
        self.start_pending_region(ctx);
        ctx.request_repaint();
    }
    pub(crate) fn poll_region_tools(&mut self, ctx: &egui::Context) {
        let frame = ctx.cumulative_frame_nr();
        if self.region_tools.poll_frame == Some(frame) {
            return;
        }
        self.region_tools.poll_frame = Some(frame);
        if self.region_tools_busy()
            && !ctx.text_edit_focused()
            && !self.dialog_open()
            && !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            self.cancel_region_tools();
        }
        if let Some(job) = &self.region_tools.job {
            if !job.request.matches(self) {
                job.cancel.store(true, Ordering::Release);
            }
            if !job.thread.as_ref().unwrap().is_finished() {
                ctx.request_repaint_after(Duration::from_millis(16));
                return;
            }
            let mut job = self.region_tools.job.take().unwrap();
            let result = job.thread.take().unwrap().join();
            if !job.cancel.load(Ordering::Acquire)
                && job.request.matches(self)
                && job
                    .source
                    .same_edit_state(&self.documents.active_session.document)
            {
                match result {
                    Ok(Ok(Some(work))) => {
                        self.publish_region(&job.request, work)
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(message)) => self.notice = Some(message.into()),
                    Err(_) => self.notice = Some(
                        "영역 계산이 중단되었습니다. 원래 그림은 유지했습니다."
                            .into(),
                    ),
                }
            }
        }
        self.start_pending_region(ctx);
    }
    fn start_pending_region(&mut self, ctx: &egui::Context) {
        if self.region_tools.job.is_some() {
            return;
        }
        let Some(request) = self.region_tools.pending.as_ref() else {
            return;
        };
        if !request.matches(self) {
            self.region_tools.pending = None;
            return;
        }
        // Closed preview dialogs can still have a cancelling worker. Keep the
        // latest click queued until its pixels and reservation are released.
        if self.local_preview_source().is_some()
            || self.transform_preview_source().is_some()
        {
            self.cancel_local_preview();
            self.cancel_transform_preview();
            ctx.request_repaint_after(Duration::from_millis(16));
            return;
        }
        let request = self.region_tools.pending.take().unwrap();
        let doc = &self.documents.active_session.document;
        let geometric = request.gesture.kind.is_geometric_selection();
        let bytes_per_pixel = if geometric {
            8
        } else if request.contiguous && request.gap_radius > 0 {
            24
        } else {
            20
        };
        let reservation =
            u64::from(doc.width) * u64::from(doc.height) * bytes_per_pixel
                + if geometric { 2 * 1024 * 1024 } else { 32 * 1024 * 1024 };
        // Starting, cancelling, superseding and no-op calculations never evict Undo.
        if !self.can_reserve_pixel_headroom(reservation) {
            self.notice = Some("영역을 계산할 메모리가 부족합니다. 다른 그림을 닫거나 크기를 줄여 주세요.".into());
            return;
        }
        let source = doc.clone();
        let snapshot = source.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let calculation = request.clone();
        let context = ctx.clone();
        match std::thread::Builder::new()
            .name("parfait-region-tool".into())
            .spawn(move || {
                let result = calculation
                    .calculate(&snapshot, || stop.load(Ordering::Acquire));
                context.request_repaint();
                result
            }) {
            Ok(thread) => {
                self.region_tools.job = Some(Job {
                    request,
                    source,
                    cancel,
                    thread: Some(thread),
                    reservation,
                })
            }
            Err(_) => self.notice = Some(
                "영역 계산을 시작하지 못했습니다. 원래 그림은 유지했습니다."
                    .into(),
            ),
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
    fn publish_region(&mut self, request: &Request, work: Document) {
        let current = &self.documents.active_session.document;
        let mut prepared = current.clone();
        // Preserve non-artwork metadata changed while calculating (name,
        // multi-layer selection). Publish only the requested coverage/pixels.
        if request.gesture.kind.is_selection() {
            prepared.selection = work.selection;
        } else if current.layers[current.active].kind.is_selection() {
            prepared.layers[prepared.active].mask =
                work.layers[work.active].mask.clone();
        } else {
            prepared.layers[prepared.active].pixels =
                work.layers[work.active].pixels.clone();
        }
        prepared.touch();
        if self.tabs.enabled
            && self.documents.logical_bytes() - current.logical_pixel_bytes()
                + prepared.logical_pixel_bytes()
                > self.documents.logical_limit
        {
            self.notice = Some(
                "영역 처리 결과가 열린 그림의 메모리 한도를 넘습니다.".into(),
            );
            return;
        }
        self.region_tools.ready = Some(prepared);
        if !self.can_reserve_pixel_headroom(0) {
            self.region_tools.ready = None;
            self.notice =
                Some("영역 처리 결과를 보관할 메모리가 부족합니다.".into());
            return;
        }
        let prepared = self.region_tools.ready.as_ref().unwrap().clone();
        let old_revision = self.documents.active_session.document.revision;
        let changed = self.edit_named_for(
            request.gesture.owner,
            if request.gesture.kind.is_geometric_selection() {
                "선택 범위"
            } else if request.gesture.kind.is_selection() {
                "자동 선택"
            } else {
                "채우기"
            },
            |doc| *doc = prepared,
        );
        self.region_tools.ready = None;
        if changed
            && !request.gesture.kind.is_selection()
            && !request.erase
            && !self.editing_selection_layer()
        {
            self.tools.recent_colors.record(request.color);
        }
        if request.gesture.kind.is_selection()
            && self.documents.active_session.document.revision != old_revision
        {
            self.retain_selection_render(old_revision);
        }
    }
    pub(crate) fn region_progress_ui(&mut self, ui: &mut egui::Ui) {
        let cancelling = self.region_tools.pending.is_none()
            && self
                .region_tools
                .job
                .as_ref()
                .is_some_and(|job| job.cancel.load(Ordering::Acquire));
        ui.add_enabled_ui(!cancelling, |ui| {
            if crate::widgets::icon(
                ui,
                crate::widgets::Icon::Close,
                false,
                "영역 계산 취소 (Esc)",
            )
            .clicked()
            {
                self.cancel_region_tools();
            }
        });
        ui.label(
            egui::RichText::new(if cancelling {
                "취소 중…"
            } else {
                "영역 계산 중…"
            })
            .size(11.),
        );
        ui.add(egui::Spinner::new().size(12.));
    }
}

#[cfg(test)]
mod tests;
