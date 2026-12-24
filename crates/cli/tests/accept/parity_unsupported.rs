use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};

const SWIFT: &[u8] = b"func getValue() -> Int { return 1 }\nfunc caller() -> Int { return getValue() }\n";
const TYPESCRIPT: &[u8] = b"function getValue(): number { return 1; }\nfunction caller(): number { return getValue(); }\n";

fn unavailable(run: Run, reason: &str) {
    assert_eq!(run.code, 3, "{}", run.describe());
    assert_eq!(run.outcome(), "unavailable", "{}", run.describe());
    assert_eq!(run.answer()["reason"], reason, "{}", run.describe());
}

fn unsupported_move(s: Scratch, path: &str, source: &[u8], target: &str, reason: &str) {
    s.write(path, source);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "move").positional("getValue").positional(target).run();
    assert_eq!(s.read(path), source, "{}", run.describe());
    assert!(!s.exists(target), "{}", run.describe());
    unavailable(run, reason);
}

fn unsupported_inline(s: Scratch, path: &str, source: &[u8], reason: &str) {
    s.write(path, source);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "inline").positional("getValue").run();
    assert_eq!(s.read(path), source, "{}", run.describe());
    unavailable(run, reason);
}

#[test]
#[ignore]
fn parity_unsupported_move_swift() {
    let item = Item::with_ting("PARITY-move-swift", "unavailable: unsupported Swift move");
    if !item.runs() {
        return;
    }
    unsupported_move(Scratch::new("move-swift"), "source.swift", SWIFT, "target.swift", "not supported for swift yet");
}

#[test]
#[ignore]
fn parity_unsupported_move_typescript() {
    let item = Item::with_ting("PARITY-move-typescript", "unavailable: unsupported TypeScript move");
    if !item.runs() {
        return;
    }
    unsupported_move(Scratch::new("move-ts"), "source.ts", TYPESCRIPT, "target.ts", "not supported for typescript yet");
}

#[test]
#[ignore]
fn parity_unsupported_inline_swift() {
    let item = Item::with_ting("PARITY-inline-swift", "unavailable: unsupported Swift inline");
    if !item.runs() {
        return;
    }
    unsupported_inline(Scratch::new("inline-swift"), "source.swift", SWIFT, "not supported for swift yet");
}

#[test]
#[ignore]
fn parity_unsupported_inline_typescript() {
    let item = Item::with_ting("PARITY-inline-typescript", "unavailable: unsupported TypeScript inline");
    if !item.runs() {
        return;
    }
    unsupported_inline(Scratch::new("inline-ts"), "source.ts", TYPESCRIPT, "not supported for typescript yet");
}
