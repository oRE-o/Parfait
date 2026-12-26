//! A standalone project copy never adopts or replaces an existing database.
use super::*;

pub(super) fn check_destination(path: &Path) -> anyhow::Result<()> {
    // An orphaned journal must never be replayed against the new database.
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut candidate = path.as_os_str().to_owned();
        candidate.push(suffix);
        match std::fs::symlink_metadata(candidate) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
            Ok(_) => anyhow::bail!(
                "기존 작업 파일이나 임시 파일이 있습니다. 다른 이름을 선택해 주세요."
            ),
        }
    }
    Ok(())
}

pub(super) fn write_copy(
    path: &Path,
    mut snapshot: Document,
    cancel: &AtomicBool,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        !cancel.load(Ordering::Acquire),
        "복제 저장을 취소했습니다."
    );
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("대상 폴더가 없습니다."))?;
    let name = path
        .file_stem()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("작업 파일 이름을 확인해 주세요."))?;
    snapshot.name = name.to_owned();
    // Close SQLite and checkpoint WAL before publishing a single file. Keep
    // sidecars in a private directory so a failed save cleans them up too.
    let folder =
        tempfile::Builder::new().prefix(".parfait-copy-").tempdir_in(parent)?;
    let temporary =
        tempfile::NamedTempFile::new_in(folder.path())?.into_temp_path();
    {
        let mut store = parfait_storage::Store::open(&temporary)?;
        store.save_original(&snapshot, None)?;
        store.mark_clean()?;
        store.checkpoint()?;
    }
    std::fs::OpenOptions::new().write(true).open(&temporary)?.sync_all()?;
    check_destination(path)?;
    anyhow::ensure!(
        !cancel.load(Ordering::Acquire),
        "복제 저장을 취소했습니다."
    );
    temporary.persist_noclobber(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::Command;
    use parfait_storage::Store;

    fn queue(
        app: &mut Parfait,
        path: &Path,
        ctx: &egui::Context,
    ) -> anyhow::Result<()> {
        app.execute_command(Command::SaveCopyProject, ctx);
        let dialog = app.exports.dialog.take().unwrap();
        app.queue_output(
            path.to_owned(),
            dialog.format,
            dialog.options,
            dialog.copy,
            ctx,
        )
    }

    fn finish(app: &mut Parfait, ctx: &egui::Context) {
        let job = app.exports.pending.as_mut().unwrap();
        job.thread.take().unwrap().join().unwrap();
        app.poll_exports(ctx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(
            app.notice.as_deref().unwrap().contains("Parfait 복제 저장 완료")
        );
    }

    #[test]
    fn project_copy_reopens_with_layers_and_original_recovers_later_edits() {
        let dir = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let mut app = Parfait::open(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        app.edit_named("Initial", |doc| *doc = Document::new(8, 8));
        let original = out.path().join("원본.parfait");
        app.save_project_to(original.clone()).unwrap();
        let bytes = std::fs::read(&original).unwrap();
        app.edit_named("Hidden draft", |doc| {
            doc.layers[1].visible = false;
            doc.layers[1].draft = true;
            doc.layers[1].pixels = Arc::new([240, 30, 10, 128].repeat(64));
        });
        let session = &app.documents.active_session;
        let key = session.key;
        let history = session.history.state_id();
        let binding = session.binding_epoch;
        let head = session.source_head.clone();
        let recent = app.recent_files.clone();
        let mut expected = session.document.clone();
        expected.name = "버전 2".into();
        let path = out.path().join("버전 2.parfait");
        queue(&mut app, &path, &ctx).unwrap();
        assert!(app.queue_project_open(path.clone()).is_err());
        assert!(app.save_project_to_for(key, path.clone()).is_err());
        app.edit_named("Later", |d| d.layers[1].opacity = 0.25);
        finish(&mut app, &ctx);
        assert_eq!(app.recent_files, recent);
        assert_eq!(std::fs::read(&original).unwrap(), bytes);
        app.undo();
        let session = &app.documents.active_session;
        assert_eq!(session.history.state_id(), history);
        assert_eq!(session.source_head, head);
        assert_eq!(session.binding_epoch, binding);
        assert_eq!(session.document.name, "원본");
        assert!(session.modified());
        app.redo();
        assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 2);
        app.queue_project_open(path.clone()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !app.tabs.pending.is_empty() {
            assert!(std::time::Instant::now() < deadline);
            app.poll_project_opens();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        let copy = &app.documents.active_session;
        assert_eq!(copy.project.as_ref(), Some(&path.canonicalize().unwrap()));
        assert_eq!(copy.document, expected);
        assert!(!copy.modified());
        app.flush_document_recovery(false).unwrap();
        drop(app);
        let mut restored = Parfait::open(dir.path().into()).unwrap();
        let session = restored.documents.get(key.document_id).unwrap();
        assert_eq!(session.document.layers[1].opacity, 0.25);
        assert_eq!(
            session.project.as_ref(),
            Some(&original.canonicalize().unwrap())
        );
        assert!(session.modified());
        restored.flush_document_recovery(true).unwrap();
    }

    #[test]
    fn project_copy_preserves_untitled_quick_mask_and_exports_selection() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        app.edit_named("Initial", |doc| {
            *doc = Document::new(6, 8);
            doc.selection = Some(parfait_core::MaskCoverage::Uniform(128));
        });
        app.execute_command(Command::QuickMask, &ctx);
        let before = app.documents.active_session.document.clone();
        let mut expected = before.persistable_projection().unwrap();
        expected.name = "선택".into();
        let path = dir.path().join("선택.parfait");
        queue(&mut app, &path, &ctx).unwrap();
        finish(&mut app, &ctx);
        let store = Store::open_read_only(&path).unwrap();
        assert!(!store.unclean().unwrap());
        assert_eq!(store.load().unwrap().unwrap().document, expected);
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.documents.active_session.project.is_none());
        assert!(app.project_is_modified());
        app.flush_document_recovery(true).unwrap();
    }

    #[test]
    fn existing_projects_recovery_sidecars_and_late_collisions_are_protected() {
        let dir = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let mut app = Parfait::open(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        app.edit_named("Initial", |doc| *doc = Document::new(8, 8));
        let path = out.path().join("original.parfait");
        app.save_project_to(path.clone()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let taken = out.path().join("taken.parfait");
        std::fs::write(&taken, b"external").unwrap();
        let orphan = out.path().join("orphan.parfait");
        std::fs::write(out.path().join("orphan.parfait-wal"), b"journal")
            .unwrap();
        for p in [
            &path,
            &taken,
            &orphan,
            &dir.path().join("recovery.parfait"),
            &out.path().join("wrong.png"),
        ] {
            assert!(queue(&mut app, p, &ctx).is_err(), "{p:?}");
            assert!(app.exports.pending.is_none());
        }
        assert!(
            write_copy(&taken, Document::new(8, 8), &AtomicBool::new(false))
                .is_err()
        );
        assert!(
            write_copy(
                &out.path().join("cancel.parfait"),
                Document::new(8, 8),
                &AtomicBool::new(true)
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&taken).unwrap(), b"external");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 3);
        app.flush_document_recovery(true).unwrap();
    }
}
