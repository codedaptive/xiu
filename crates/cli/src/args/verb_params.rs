use super::{Param, ParamKind, Verb};

/// A named, non-positional argument.
const fn param(name: &'static str, kind: ParamKind, required: bool, about: &'static str) -> Param {
    Param { name, kind, required, positional: false, about }
}

/// A required text argument given by position on the command line (`rename <symbol> <new_name>`).
const fn main_arg(name: &'static str, about: &'static str) -> Param {
    Param { name, kind: ParamKind::Text, required: true, positional: true, about }
}

const BASE_HASH: Param = param(
    "base_hash",
    ParamKind::Text,
    false,
    "the file's hash as you read it; the change is refused as stale if the file has changed since",
);

const EDIT: &[Param] = &[
    main_arg("symbol", "the symbol to edit, by name"),
    param("old_source", ParamKind::Text, true, "the symbol's source as you expect it now"),
    param("new_source", ParamKind::Text, true, "the symbol's new source"),
    BASE_HASH,
];

const EDIT_FILE: &[Param] = &[
    main_arg("path", "the file to edit, relative to the repository"),
    param("old_string", ParamKind::Text, true, "the text to replace"),
    param("new_string", ParamKind::Text, true, "the text to put in its place"),
    param("replace_all", ParamKind::Flag, false, "replace every match instead of exactly one"),
    BASE_HASH,
];

const WRITE: &[Param] = &[
    main_arg("path", "the file to write, relative to the repository"),
    param("content", ParamKind::Text, true, "the file's whole new text"),
    param(
        "base_hash",
        ParamKind::Text,
        false,
        "the file's hash as you read it, or `absent` when the file must not exist yet",
    ),
];

const RENAME: &[Param] = &[
    main_arg("symbol", "the symbol to rename, by name"),
    main_arg("new_name", "the symbol's new name"),
];

const MOVE: &[Param] = &[
    main_arg("symbol", "the symbol to move, by name"),
    main_arg("target_path", "the file to move it to, relative to the repository"),
];

const INLINE: &[Param] = &[
    main_arg("symbol", "the symbol to inline, by name"),
    param("delete", ParamKind::Flag, false, "delete the symbol once every use is inlined"),
];

const DELETE: &[Param] = &[
    main_arg("symbol", "the symbol to delete, by name"),
    param(
        "cascade",
        ParamKind::Choice(&["off", "preview", "apply"]),
        false,
        "what to do with code only the symbol uses: off, preview or apply",
    ),
    param("allow_test_callers", ParamKind::Flag, false, "delete even when tests still call the symbol"),
];

const BATCH: &[Param] = &[param(
    "items",
    ParamKind::Items,
    true,
    "a JSON array of changes (edit, edit_file, move_file, delete_file), written as one",
)];

const UNDO: &[Param] = &[main_arg("batch_id", "the id of the written batch to undo")];

const STATS: &[Param] =
    &[param("since", ParamKind::Text, false, "the period to sum: <n>d, <n>h or a date YYYY-MM-DD; default 7d")];

impl Verb {
    /// The arguments the command takes, in order. `dry_run`, which every command takes, is not listed.
    pub fn params(self) -> &'static [Param] {
        match self {
            Verb::Edit => EDIT,
            Verb::EditFile => EDIT_FILE,
            Verb::Write => WRITE,
            Verb::Rename => RENAME,
            Verb::Move => MOVE,
            Verb::Inline => INLINE,
            Verb::Delete => DELETE,
            Verb::Batch => BATCH,
            Verb::Undo => UNDO,
            Verb::Stats => STATS,
        }
    }
}
