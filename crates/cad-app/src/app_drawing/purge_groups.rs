impl Application {

    /// The empty-group half of `PURGE`: one group-table batch / one undo step.
    ///
    /// Only a group with no members is unused; a group that still holds members
    /// is a named per-object refusal (`group.in_use`). The write goes through the
    /// same validated `apply_group_changes` / history path `GROUP DELETE` uses,
    /// so a stale group batch refuses the whole write and changes nothing.
    fn purge_groups(
        &mut self,
        command: &Command,
        requested_names: Option<&[String]>,
    ) -> CadResult<(usize, Option<Arc<ChangeSet>>, Vec<Diagnostic>)> {
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut diagnostics = Vec::new();
        let all_groups: Vec<(cad_db::GroupSeq, String)> = drawing
            .groups()
            .map(|row| (row.seq, row.name.clone()))
            .collect();
        let groups = match requested_names {
            Some(names) => select_named_targets(
                &all_groups,
                "group",
                "group",
                names,
                "purge.group_refused",
                &mut diagnostics,
            ),
            None => all_groups,
        };
        let mut staged = std::collections::BTreeSet::new();
        let mut patches = Vec::new();
        let mut removed = 0usize;
        for (seq, name) in groups {
            if !staged.insert(seq) {
                continue;
            }
            let Some(row) = drawing.group(seq).cloned() else {
                continue;
            };
            if !row.members.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "purge.group_refused".into(),
                    message: format!(
                        "PURGE: group '{name}' was not removed: group.in_use: group '{}' ({}) \
                         still contains {} member(s); remove them first",
                        row.name,
                        row.seq.0,
                        row.members.len()
                    ),
                });
                continue;
            }
            patches.push(cad_db::GroupPatch {
                seq,
                before: Some(row),
                after: None,
            });
            removed += 1;
            diagnostics.push(Diagnostic {
                object: None,
                code: "purge.group_removed".into(),
                message: format!("PURGE: removed unused group '{name}'"),
            });
        }
        if patches.is_empty() {
            diagnostics.push(Diagnostic {
                object: None,
                code: "purge.groups_none".into(),
                message: "PURGE: no unused empty group row could be removed".into(),
            });
            return Ok((0, None, diagnostics));
        }
        let changes =
            self.commit_group_change(command.document, &drawing, "purge groups", patches)?;
        Ok((removed, Some(Arc::new(changes)), diagnostics))
    }
}
