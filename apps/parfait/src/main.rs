#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod alignment;
mod app;
mod brush_details;
mod brush_stroke;
mod brush_widgets;
mod brushes;
mod calibration;
mod canvas;
mod canvas_render;
mod chrome;
mod color_settings;
mod curve_editor;
mod diagnostics;
mod display;
mod document_session;
mod document_tabs;
mod documents;
mod editing;
mod editor_window;
mod error_dialog;
mod file_dialog;
mod file_exports;
mod file_opens;
mod folder_ui;
mod history_palette;
mod image_edit;
mod image_import;
mod image_preview;
mod layer_commands;
mod layer_controls;
mod layer_details;
mod layer_mask;
mod layer_organize;
mod layer_properties;
mod layers;
mod local_materials;
mod mask_area;
mod memory_budget;
mod menus;
#[cfg(test)]
mod multi_document_tests;
mod named_presets;
mod native_content;
mod navigator;
mod new_drawing;
mod panels;
mod pixel_selection;
mod preferences;
mod project_loader;
mod project_paths;
mod project_revert;
mod project_state;
mod psd_import;
mod quick_mask;
mod raster_conversion;
mod recent_files;
mod recovery_runtime;
mod region_tools;
mod rulers;
mod screen_picker;
mod selection_brush;
mod selection_launcher;
mod selection_layers;
#[cfg(test)]
mod session_target_tests;
mod settings;
mod settings_file;
mod shortcuts;
mod source_saves;
mod status_notice;
mod theme;
mod tool_gestures;
mod tool_sliders;
mod tools;
mod ui_text;
mod widgets;
mod window_render_cache;
mod work_info;
mod workspace;
mod zoom_levels;
use std::path::PathBuf;

fn main() {
    if let Err(err) = run() {
        eprintln!("Parfait: {err:#}");
        // Unattended captures cannot dismiss a native error before app startup.
        if std::env::args().any(|arg| arg == "--screenshot-once") {
            std::process::exit(1);
        }
        rfd::MessageDialog::new()
            .set_title("Parfait could not open")
            .set_description(format!("{err:#}"))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
fn run() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    // Unattended UI checks must explicitly choose a separate profile.
    let once = args.windows(2).find(|p| p[0] == "--screenshot-once");
    if once.is_some() {
        anyhow::ensure!(
            args.windows(2).any(|p| p[0] == "--data-dir"),
            "--screenshot-once requires --data-dir"
        );
    }
    let mut dir = args
        .windows(2)
        .find(|p| p[0] == "--data-dir")
        .map(|p| PathBuf::from(&p[1]))
        .unwrap_or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .or_else(|| std::env::var_os("XDG_DATA_HOME"))
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                        .join(".local/share")
                })
                .join("Parfait")
        });
    if let Some(capture) = once {
        anyhow::ensure!(
            !dir.join("session.sqlite").try_exists()?
                && !dir.join("recovery.parfait").try_exists()?
                && !std::path::Path::new(&capture[1]).try_exists()?,
            "Use a fresh QA profile and a new screenshot path"
        );
    }
    let mut app = loop {
        match app::Parfait::open(dir.clone()) {
            Ok(app) => break app,
            Err(error) if once.is_some() => return Err(error),
            Err(error) => {
                let retry=rfd::MessageDialog::new().set_title("Recovery folder unavailable")
                    .set_description(format!("{error:#}\n\nThe existing files are preserved. Choose another recovery folder to open originals manually?"))
                    .set_buttons(rfd::MessageButtons::YesNo).set_level(rfd::MessageLevel::Error).show();
                if retry != rfd::MessageDialogResult::Yes {
                    return Err(error);
                }
                let Some(next) = rfd::FileDialog::new()
                    .set_title("Choose a different recovery folder")
                    .pick_folder()
                else {
                    return Err(error);
                };
                dir = next;
            }
        }
    };
    app.capture =
        once.or_else(|| args.windows(2).find(|p| p[0] == "--screenshot")).map(
            |p| diagnostics::Capture::new(PathBuf::from(&p[1]), once.is_some()),
        );
    if once.is_some()
        && args.iter().any(|arg| arg == "--empty-workspace")
        && app.documents.tab_order.len() == 1
        && app.documents.active_session.pristine()
        && let Some(id) = app.documents.active_id()
    {
        anyhow::ensure!(
            app.close_document_tab(id),
            "Cannot preview empty workspace"
        );
    }
    if once.is_some()
        && let Some(pair) = args.windows(2).find(|p| p[0] == "--preview-psd")
    {
        app.preview_psd_file(PathBuf::from(&pair[1]))?;
    }
    // Preview a local image in an isolated QA session. Never confirm placement.
    if once.is_some()
        && let Some(pair) = args.windows(2).find(|p| p[0] == "--preview-layer")
    {
        app.preview_layer_file(PathBuf::from(&pair[1]))?;
    }
    if once.is_some()
        && args.iter().any(|arg| arg == "--start-guide")
        && !app.dialog_open()
    {
        app.settings.start_open = true;
        app.settings.offer_start = false;
    }
    if args.iter().any(|arg| arg == "--calibrate-pressure") {
        app.calibration_dialog =
            Some(calibration::CalibrationDialog::new(app.calibration.clone()));
    }
    if once.is_some()
        && let Some(category) = args
            .windows(2)
            .find(|a| a[0] == "--tool-properties")
            .and_then(|a| match a[1].as_str() {
                "picker" => Some(tools::ToolCategory::Picker),
                "hand" => Some(tools::ToolCategory::Move),
                "auto" => Some(tools::ToolCategory::AutoSelect),
                _ => None,
            })
    {
        app.choose_tool_category(category);
    }
    if args.iter().any(|arg| arg == "--brush-details") {
        app.brush_details.open = true;
    }
    if once.is_some() && args.iter().any(|arg| arg == "--brush-test") {
        app.brush_details.open_scratchpad();
    }
    if args.iter().any(|arg| arg == "--stroke-settings") {
        app.brush_details.open_stroke_settings();
    }
    if args.iter().any(|arg| arg == "--brush-dynamics") {
        app.brush_details.open_pressure_dynamics();
    }
    let transform_command =
        args.windows(2).find(|a| a[0] == "--transform").and_then(|a| {
            Some(match a[1].as_str() {
                "mesh" => shortcuts::Command::EditTransformMesh,
                "pins" => shortcuts::Command::EditTransformPins,
                "free" => shortcuts::Command::EditTransformFree,
                "rotate" => shortcuts::Command::EditTransformRotate,
                "scale" => shortcuts::Command::EditTransformScaleRotate,
                _ => return None,
            })
        });
    // Review a local editor without applying it or touching a project file.
    let edit_command =
        args.windows(2).find(|a| a[0] == "--edit").and_then(|a| {
            Some(match a[1].as_str() {
                "levels" => shortcuts::Command::EditLevels,
                "curve" => shortcuts::Command::EditToneCurve,
                "balance" => shortcuts::Command::EditColorBalance,
                "gradient" => shortcuts::Command::EditGradientMap,
                "hsv" => shortcuts::Command::EditHsl,
                "shade" => shortcuts::Command::EditAutoShade,
                "resize" => shortcuts::Command::EditResolution,
                "canvas" => shortcuts::Command::EditCanvasSize,
                "psd-output" if once.is_some() => shortcuts::Command::ExportPsd,
                "about" if once.is_some() => shortcuts::Command::About,
                "grid" if once.is_some() => shortcuts::Command::GridSettings,
                "view-90" if once.is_some() => shortcuts::Command::View90,
                "selection-launcher" if once.is_some() => {
                    shortcuts::Command::SelectAll
                }
                "hidden-edges" if once.is_some() => {
                    shortcuts::Command::SelectionEdges
                }
                "fonts" if once.is_some() => {
                    shortcuts::Command::EditFontSettings
                }
                "preferences" => shortcuts::Command::EditPreferences,
                "swatches" => shortcuts::Command::ColorSet,
                "color" if once.is_some() => shortcuts::Command::ColorSettings,
                "color-sliders" if once.is_some() => {
                    shortcuts::Command::ColorSlider
                }
                "slider-panel" if once.is_some() => {
                    shortcuts::Command::PaletteSliders
                }
                "swatch-panel" if once.is_some() => {
                    shortcuts::Command::PaletteSwatches
                }
                "layer-properties" if once.is_some() => {
                    shortcuts::Command::PaletteLayerProperties
                }
                "tool-sliders" if once.is_some() => {
                    shortcuts::Command::PaletteToolSliders
                }
                "reference" if once.is_some() => {
                    shortcuts::Command::PaletteSubView
                }
                "work-info" if once.is_some() => {
                    shortcuts::Command::PaletteWorkInfo
                }
                "align-panel" if once.is_some() => {
                    shortcuts::Command::PaletteAlignment
                }
                "quick-access" if once.is_some() => {
                    shortcuts::Command::PaletteQuickAccess
                }
                "quick-menu" => shortcuts::Command::ShowQuickMenu,
                "shortcuts" if once.is_some() => {
                    shortcuts::Command::ShortcutSettings
                }
                "illustration-workspace" if once.is_some() => {
                    shortcuts::Command::IllustrationWorkspace
                }
                "comic-workspace" if once.is_some() => {
                    shortcuts::Command::ComicWorkspace
                }
                "export-jpeg" if once.is_some() => {
                    shortcuts::Command::ExportJpeg
                }
                "export-psd" if once.is_some() => shortcuts::Command::ExportPsd,
                "export-png" if once.is_some() => {
                    shortcuts::Command::SaveCopyPng
                }
                "new-drawing" if once.is_some() => {
                    shortcuts::Command::NewDrawing
                }
                "workspaces" if once.is_some() => {
                    shortcuts::Command::ManageWorkspaces
                }
                "command-bar" => shortcuts::Command::EditCommandBarSettings,
                "brightness" => shortcuts::Command::EditBrightnessContrast,
                "posterize" => shortcuts::Command::EditPosterize,
                "threshold" => shortcuts::Command::EditThreshold,
                _ => return None,
            })
        });
    let hsv_preview =
        args.windows(2).find(|a| a[0] == "--edit-values").and_then(|a| {
            let values: Vec<_> = a[1]
                .split(',')
                .map(str::parse::<f32>)
                .collect::<Result<_, _>>()
                .ok()?;
            (values.len() == 3 && values.iter().all(|n| n.is_finite()))
                .then(|| [values[0], values[1], values[2]])
        });
    if once.is_some() && args.iter().any(|a| a == "--demo-export") {
        app.new_document_tab(diagnostics::export_sample())?;
    }
    if once.is_some() && args.iter().any(|a| a == "--demo-layers") {
        app.new_document_tab(layers::preview_stack())?;
        if args.iter().any(|a| a == "--navigator-detail") {
            let view = &mut app.documents.active_session.view;
            view.rotate_to(17_f32.to_radians());
            view.request_zoom(canvas::ViewZoom::Scale(2.));
            view.pan = eframe::egui::vec2(110., 36.);
        }
    }
    if args.iter().any(|a| a == "--demo-tabs")
        && app.documents.tab_order.len() == 1
    {
        let original = app.documents.active_id().unwrap();
        let source = app.documents.active_session.document.clone();
        for n in 1..=2 {
            let mut doc = source.clone();
            doc.name = format!("그림 {} · 탭 확인", n + 1);
            for i in 0..doc.layers.len() {
                doc.edit_layer_pixels(
                    i,
                    parfait_core::PixelEdit::Hsl {
                        hue: n as f32 * 65.,
                        saturation: 0.,
                        lightness: 0.,
                    },
                );
            }
            app.new_document_tab(doc)?;
        }
        app.activate_document(original, false);
        if once.is_some()
            && args.iter().any(|arg| arg == "--preview-close")
            && let Some(&id) = app.documents.tab_order.last()
        {
            app.request_tab_close(id);
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_inner_size([1440., 920.])
            .with_min_inner_size(chrome::MAIN_MIN_SIZE),
        ..Default::default()
    };
    if once.is_some() && args.iter().any(|s| s == "--launcher-settings") {
        app.selection_launcher.settings_open = true;
    }
    let preview_selection =
        once.is_some() && args.iter().any(|s| s == "--transform-selection");
    let preview_layouts =
        once.is_some() && args.iter().any(|s| s == "--workspace-files");
    let preview_shortcut_files =
        once.is_some() && args.iter().any(|s| s == "--shortcut-files");
    if once.is_some() && args.iter().any(|s| s == "--shortcut-swap") {
        app.open_shortcut_settings();
        if let Some(editor) = app.shortcut_editor.as_mut() {
            editor.preview_swap();
        }
    }
    let preview_palette = args
        .windows(2)
        .find(|p| once.is_some() && p[0] == "--preview-palette")
        .map(|p| PathBuf::from(&p[1]));
    let preview_skin = args
        .windows(2)
        .find(|p| once.is_some() && p[0] == "--preview-pskin")
        .map(|p| PathBuf::from(&p[1]));
    let preview_profiles =
        once.is_some() && args.iter().any(|s| s == "--preference-presets");
    let preview_tips: Vec<_> = args
        .windows(2)
        .filter(|p| {
            once.is_some()
                && matches!(p[0].as_str(), "--preview-abr" | "--preview-tip")
        })
        .map(|p| PathBuf::from(&p[1]))
        .collect();
    let preview_formats =
        once.is_some() && args.iter().any(|s| s == "--brush-formats");
    let preview_canvas_brush =
        once.is_some() && args.iter().any(|s| s == "--canvas-brush");
    app.file_opens.preview_drop =
        once.is_some() && args.iter().any(|s| s == "--brush-drop");
    let preview_brush_pack =
        once.is_some() && args.iter().any(|s| s == "--brush-pack");
    let preview_brush_export =
        once.is_some() && args.iter().any(|s| s == "--brush-export");
    let preview_rename =
        once.is_some() && args.iter().any(|s| s == "--brush-rename");
    let preview_recent =
        once.is_some() && args.iter().any(|s| s == "--brush-recent");
    let preview_scale_menu =
        once.is_some() && args.iter().any(|a| a == "--scale-menu");
    let preview_layer_blend =
        once.is_some() && args.iter().any(|a| a == "--layer-blend");
    let preview_layer_menu =
        once.is_some() && args.iter().any(|a| a == "--layer-menu");
    let preview_properties =
        once.is_some() && args.iter().any(|s| s == "--property-picker");
    let preview_tool_menu =
        once.is_some() && args.iter().any(|s| s == "--tool-menu");
    let preview_finder =
        once.is_some() && args.iter().any(|s| s == "--brush-finder");
    eframe::run_native(
        "Parfait",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            if let Err(error) = app.apply_font_options(&cc.egui_ctx) {
                app.notice = Some(error.to_string());
            }
            if preview_shortcut_files {
                app.execute_command(
                    shortcuts::Command::ShortcutPresets,
                    &cc.egui_ctx,
                );
                if let Some(pair) =
                    args.windows(2).find(|p| p[0] == "--preview-pkeys")
                    && let Some(editor) = &mut app.shortcut_editor
                {
                    editor.preview_shortcut_file(
                        std::path::Path::new(&pair[1]),
                        &app.presets,
                    );
                    if let Some(pair) =
                        args.windows(2).find(|p| p[0] == "--find-link")
                    {
                        cc.egui_ctx.data_mut(|data| {
                            data.insert_temp(
                                eframe::egui::Id::new("capture-link-search"),
                                pair[1].clone(),
                            )
                        });
                    }
                }
            } else if let Some(path) = preview_palette {
                app.preview_swatch_drop(&cc.egui_ctx, &path);
            } else if let Some(path) = preview_skin {
                app.preview_skin_drop(&cc.egui_ctx, &path);
            } else if preview_profiles {
                if let Some(file) =
                    args.windows(2).find(|pair| pair[0] == "--preview-pprefs")
                {
                    app.preview_preference_file(
                        &cc.egui_ctx,
                        std::path::Path::new(&file[1]),
                    );
                } else {
                    app.execute_command(
                        shortcuts::Command::PreferencePresets,
                        &cc.egui_ctx,
                    );
                }
            }
            if !preview_tips.is_empty() {
                app.queue_tips(&preview_tips, &cc.egui_ctx)?;
                if args.iter().any(|s| s == "--convert-tips") {
                    cc.egui_ctx.data_mut(|d| {
                        d.insert_temp(
                            eframe::egui::Id::new("preview-tip-convert"),
                            true,
                        )
                    });
                }
                if let Some(index) = args
                    .windows(2)
                    .find(|p| p[0] == "--solo-tip")
                    .and_then(|p| p[1].parse::<usize>().ok())
                    .and_then(|n| n.checked_sub(1))
                {
                    cc.egui_ctx.data_mut(|d| {
                        d.insert_temp(
                            eframe::egui::Id::new("preview-tip-solo"),
                            index,
                        )
                    });
                }
                let more: Vec<_> = args
                    .windows(2)
                    .filter(|p| p[0] == "--append-tip")
                    .map(|p| PathBuf::from(&p[1]))
                    .collect();
                if !more.is_empty() {
                    cc.egui_ctx.data_mut(|d| {
                        d.insert_temp(
                            eframe::egui::Id::new("preview-tip-append"),
                            more,
                        )
                    });
                }
                if let Some(pair) =
                    args.windows(2).find(|p| p[0] == "--sheet-grid")
                    && let Some((x, y)) = pair[1].split_once('x')
                    && let (Ok(x), Ok(y)) = (x.parse::<u32>(), y.parse::<u32>())
                    && (1..=128).contains(&x)
                    && (1..=128).contains(&y)
                {
                    cc.egui_ctx.data_mut(|d| {
                        d.insert_temp(
                            eframe::egui::Id::new("preview-sheet"),
                            [x, y],
                        );
                        if let Some(pair) =
                            args.windows(2).find(|p| p[0] == "--sheet-insets")
                            && let Ok(values) = pair[1]
                                .split(',')
                                .map(str::parse::<u32>)
                                .collect::<Result<Vec<_>, _>>()
                            && let Ok(insets) = <[u32; 6]>::try_from(values)
                        {
                            d.insert_temp(
                                eframe::egui::Id::new("preview-insets"),
                                insets,
                            );
                        }
                    });
                }
                for (flag, key) in [
                    ("--tip-list", "preview-tip-list"),
                    ("--mask-options", "preview-tip-masks"),
                    ("--edit-tip", "preview-tip-edit"),
                    ("--batch-spacing", "preview-tip-spacing"),
                ] {
                    if args.iter().any(|s| s == flag) {
                        cc.egui_ctx.data_mut(|d| {
                            d.insert_temp(eframe::egui::Id::new(key), true)
                        });
                        break;
                    }
                }
            }
            if preview_formats {
                app.open_brush_formats(&cc.egui_ctx);
            }
            if preview_canvas_brush {
                app.preview_canvas_brush(&cc.egui_ctx)?;
            }
            if preview_brush_pack {
                app.begin_pack(&cc.egui_ctx);
                let pipe = args.iter().any(|s| s == "--gih-pipe");
                if pipe || args.iter().any(|s| s == "--png-sheet") {
                    app.preview_pack_layout(pipe);
                }
            }
            if preview_brush_export
                && let Some(slot) = app.presets.iter().position(|p| {
                    matches!(p.brush.tip, parfait_core::BrushTip::Image { .. })
                })
            {
                app.begin_brush_export(Some(slot), &cc.egui_ctx);
            }
            if preview_rename {
                app.begin_brush_name(Some(0), &cc.egui_ctx);
            }
            if preview_recent {
                app.preview_recent_brushes(&cc.egui_ctx);
            } else if preview_scale_menu {
                cc.egui_ctx.data_mut(|d| {
                    d.insert_temp(
                        eframe::egui::Id::new("capture_scale_menu"),
                        true,
                    )
                });
            } else if preview_layer_blend {
                cc.egui_ctx.data_mut(|d| {
                    d.insert_temp(
                        eframe::egui::Id::new("capture_layer_blend"),
                        true,
                    )
                });
            } else if preview_layer_menu {
                cc.egui_ctx.data_mut(|d| {
                    d.insert_temp(
                        eframe::egui::Id::new("capture_layer_menu"),
                        true,
                    )
                });
            } else if preview_properties {
                cc.egui_ctx.data_mut(|d| {
                    d.insert_temp(
                        eframe::egui::Id::new("capture_property_picker"),
                        true,
                    )
                });
            } else if preview_tool_menu {
                cc.egui_ctx.data_mut(|d| {
                    d.insert_temp(
                        eframe::egui::Id::new("capture_tool_menu"),
                        true,
                    )
                });
            } else if preview_finder {
                cc.egui_ctx.data_mut(|d| {
                    d.insert_temp(
                        eframe::egui::Id::new("capture_brush_finder"),
                        true,
                    )
                });
            }
            if preview_layouts {
                app.execute_command(
                    shortcuts::Command::WorkspaceFiles,
                    &cc.egui_ctx,
                );
            }
            if let Some(command) = transform_command.or(edit_command) {
                if command == shortcuts::Command::SelectionEdges
                    || (preview_selection && command.is_raster_transform())
                {
                    app.execute_command(
                        shortcuts::Command::SelectAll,
                        &cc.egui_ctx,
                    );
                }
                app.execute_command(command, &cc.egui_ctx);
                if command == shortcuts::Command::PaletteSubView
                    && let Some(pair) =
                        args.windows(2).find(|p| p[0] == "--reference-image")
                {
                    app.queue_reference(PathBuf::from(&pair[1]))?;
                }
                if let Some(values) = hsv_preview {
                    app.configure_hsv_preview(values);
                }
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| anyhow::anyhow!(e.to_string()))
}
