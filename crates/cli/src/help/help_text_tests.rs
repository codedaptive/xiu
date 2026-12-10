use super::help_text;

#[test]
fn help_text_lists_commands_flags_exit_codes_and_savings_ending_with_next() {
    let text = help_text();
    let lines: Vec<&str> = text.lines().collect();
    let rows = [
        "usage: ccxiu [--json] [--quiet] [--repo <path>] <command> <main arguments> [--dry-run] [--<argument> <value>]",
        "       ccxiu serve --mcp",
        "       ccxiu stats [--since <span>] [--json]",
        "  edit <symbol> --old-source <value> --new-source <value> [--base-hash <value>]",
        "  edit-file <path> --old-string <value> --new-string <value> [--replace-all] [--base-hash <value>]",
        "  write <path> --content <value> [--base-hash <value>]",
        "  rename <symbol> <new_name>",
        "  move <symbol> <target_path>",
        "  inline <symbol> [--delete]",
        "  delete <symbol> [--cascade <value>] [--allow-test-callers]",
        "  batch --items <value> (not in this build yet)",
        "  undo <batch_id> (not in this build yet)",
        "  stats [--since <value>]",
        "  -h, --help        this text",
        "  --repo <path>     the repository to change (default: the current folder)",
        "  CODECHI_REPO      the repository, when --repo is not given",
        "  CODECHI_FORMAT    text or json",
        "  CODECHI_NO_COLOR  1 turns colour off",
        "  0 done, or planned under --dry-run",
        "  1 refused: unsafe, ambiguous, would not parse, outside the walls, or the old text was not found",
        "  2 the command or its arguments could not be read",
        "  3 Code Chi Ting is not available, or does not answer the question this command needs",
        "  4 stale: a file's hash differs from the one given",
        "  5 the disk or the file system failed; nothing is left half-written, and next says what to do",
    ];
    for row in rows {
        assert!(lines.contains(&row), "missing {row:?} in:\n{text}");
    }
    assert_eq!(lines.last(), Some(&"next: ccxiu --json <command> ... to get one JSON answer"));
    // The tokens-saved paragraph: the switches, files and variable a person or program acts on.
    let tokens = [
        "CODETEAM_SESSION",
        "CCXIU_TOKENS_SAVED",
        "savings_line = true",
        "ccxiu stats",
        "[ccxiu] saved ≈",
        "~/.config/ccxiu/config.toml",
        "~/.local/state/ccxiu/savings.jsonl",
        "tokens_saved",
        "characters / 4",
    ];
    for token in tokens {
        assert!(text.contains(token), "missing {token:?} in:\n{text}");
    }
}
