use super::*;

/// PURGELEGACY — rebuild proxy/AEC entities as native geometry and strip
/// vendor dictionaries, then offer to Save As a clean OpenCADStudio file.
/// See [`crate::scene::legacy`] for the document-level work.
fn start_purgelegacy(app: &mut OpenCADStudio, _command_text: &str, i: usize) -> Option<Task<Message>> {
    use crate::command::KeywordCommand;
    let c = KeywordCommand::new(
        "PURGELEGACY",
        "PURGELEGACY  [All / Report] <All>:",
        vec![("All", "ALL", None), ("Report", "REPORT", None)],
    )
    .with_default("ALL");
    app.command_line.push_info(&c.prompt());
    app.tabs[i].active_cmd = Some(Box::new(c));
    Some(Task::none())
}

inventory::submit!(crate::app::commands::AppCommandStart::new(
    &["PURGELEGACY"],
    start_purgelegacy
));

/// `PURGELEGACY All` rebuilds and strips, then offers the clean drawing as a
/// fresh file; `PURGELEGACY Report` only lists what it would do.
fn start_purgelegacy_args(app: &mut OpenCADStudio, command_text: &str, i: usize) -> Option<Task<Message>> {
    let sub = command_text
        .split_whitespace()
        .nth(1)
        .unwrap_or("ALL")
        .to_uppercase();
    let plan = crate::scene::legacy::plan(&app.tabs[i].scene.session.document);

    if sub == "REPORT" {
        app.report_legacy_plan(&plan);
        return Some(Task::none());
    }
    if sub != "ALL" {
        app.command_line.push_error(
            crate::tf!(
                "PURGELEGACY: unknown option \"{sub}\" — use All or Report."
            )
            .as_ref(),
        );
        return Some(Task::none());
    }
    if plan.is_empty() {
        app.command_line
            .push_output(crate::t!("PURGELEGACY: no legacy objects found.").as_ref());
        return Some(Task::none());
    }

    app.report_legacy_plan(&plan);
    app.push_undo_snapshot(i, "PURGELEGACY");
    let report = crate::scene::legacy::apply(&mut app.tabs[i].scene.session.document);
    app.tabs[i].dirty = true;
    app.tabs[i].scene.session.deselect_all();
    app.tabs[i].scene.rebuild_derived_caches();
    app.refresh_layer_panel();

    let converted = report.proxies_converted + report.unknowns_converted;
    app.command_line.push_output(
        crate::tf!(
            "PURGELEGACY: rebuilt {converted} legacy object(s) as {} native entit(y|ies).",
            report.pieces_added
        )
        .as_ref(),
    );
    app.command_line.push_output(
        crate::tf!(
            "PURGELEGACY: removed {} object(s) without usable graphics, {} unreachable object(s), {} vendor APPID(s).",
            report.no_graphics_removed + report.undecodable_removed,
            report.objects_gced(),
            report.app_ids_removed.len()
        )
        .as_ref(),
    );
    if report.repair_actions > 0 {
        app.command_line.push_output(
            crate::tf!(
                "PURGELEGACY: {} repair action(s) applied.",
                report.repair_actions
            )
            .as_ref(),
        );
    }

    // Offer the cleaned drawing as a fresh file, keeping the
    // original untouched — same flow as the recovery save-as.
    if !app.lifecycle.read_only {
        let task = app.open_save_dialog_window(i);
        let (ext, _) = crate::io::parse_save_format("DWG 2018");
        let stem = app.tabs[i]
            .current_path
            .as_ref()
            .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| app.tabs[i].tab_display_name());
        app.save_dialog.save_dialog_format = "DWG 2018".to_string();
        app.save_dialog.save_dialog_filename = format!("{stem}_OCS.{ext}");
        app.command_line.push_info(
            crate::t!("PURGELEGACY: choose a destination to save the clean drawing.").as_ref(),
        );
        Some(task)
    } else {
        app.command_line.push_error(
            crate::t!("PURGELEGACY: read-only session — saving is disabled.").as_ref(),
        );
        Some(Task::none())
    }
}

inventory::submit!(crate::app::commands::AppCommandPrefix {
    prefix: "PURGELEGACY ",
    start: start_purgelegacy_args,
});

impl OpenCADStudio {
    /// AUDIT-style listing, capped like the audit report so a SENIC-sized
    /// drawing doesn't flood the command line.
    fn report_legacy_plan(&mut self, plan: &crate::scene::legacy::LegacyPlan) {
        self.command_line.push_output(
            crate::tf!(
                "PURGELEGACY: {} proxy/AEC entit(y|ies) ({} with usable graphics), {} unknown entit(y|ies).",
                plan.proxy_entities,
                plan.with_graphics,
                plan.unknown_entities
            )
            .as_ref(),
        );
        if plan.vendor_nod_keys.is_empty() {
            self.command_line
                .push_output(crate::t!("PURGELEGACY: no vendor dictionaries.").as_ref());
        } else {
            self.command_line.push_output(
                crate::tf!(
                    "PURGELEGACY: {} vendor dictionary ent(ry|ies):",
                    plan.vendor_nod_keys.len()
                )
                .as_ref(),
            );
            for name in plan.vendor_nod_keys.iter().take(50) {
                self.command_line.push_info(&format!("  {name}"));
            }
            if plan.vendor_nod_keys.len() > 50 {
                self.command_line.push_info(&format!(
                    "  … {} more",
                    plan.vendor_nod_keys.len() - 50
                ));
            }
        }
    }
}
