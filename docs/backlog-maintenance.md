# Community PR Assessment Maintenance (zlarp)

Work in the authoritative local checkout. Record the local HEAD, community repository/ref and exact fetched tip, assessment time, and starting dirty-file inventory before comparing. Preserve concurrent work and assess both newly changed paths and unresolved historical differences. A merge ancestry result alone is not feature coverage.

Use the read-only [PR grouping tool](../tools/pr-groups/README.md) to snapshot related open PRs:

```powershell
python -X utf8 tools/pr-groups/pr_groups.py --repo larpcity/larp --save-json prs.json
python -X utf8 tools/pr-groups/pr_groups.py --from-json prs.json
python -X utf8 tools/pr-groups/pr_groups.py --from-json prs.json --pr 1563
```

Live reads require authenticated `gh`. Keep the capture time and repository with the snapshot; an old open-PR count must not be presented as today's count. The tool reads all nested commit/file/label pages, normalizes UTF-8 output and escapes titles in Markdown. It groups by shared commits, references and non-hub source overlap. Large PRs and common hub/docs/locale paths need manual review; group membership is a review aid, not proof of supersession or equivalence.

For each PR/function group record: source commits and reversions at the chosen tip; local equivalents and differing defaults; adopted hunks, explicit local-policy exclusions and unresolved dependencies; regression commands/results; and hardware/game acceptance still needed. Review settings keys, multilingual descriptions, environment locks, backups, input context/release behavior and GPU ownership before claiming compatibility. Keep per-path decisions and per-commit cross references consistent; do not close older deferred items because adjacent code changed.

Use [the current assessment](community-main-06c7b85-2026-12-08.md) and its JSON ledger as a concrete example. `adapted` means the described source adaptation, `already-covered` identifies an existing equivalent, `local-policy` records an intentional difference, and `pending`/`partial` remain work. Runtime acceptance is tracked separately. A historical full-difference inventory is not a completed audit.

This local adaptation does not copy community ownership rules, backlog targets, scheduled workflows or automatic GitHub comments. The grouping tool cannot post comments or merge/label PRs. Publishing assessments or changing remote PR state requires a task that authorizes that action.
