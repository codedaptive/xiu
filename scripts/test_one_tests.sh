#!/bin/sh
# test_one_tests.sh: checks test_one.sh's path handling. Each case runs test_one.sh with CARGO=echo, so cargo is
# never called and no test runs, and compares its whole output (bar trailing newlines) and exit code with what they
# must be.
# Run from the repository root (make script-test).
set -u
here=$(dirname "$0")
fails=0

# check NAME DIR GROUP EXIT OUTPUT: test_one.sh exits EXIT and prints exactly OUTPUT, bar trailing newlines.
# CARGO_TEST_ARGS is cleared, since test_one.sh reads it and a value left in the environment would change the command
# it prints.
check() {
    out=$(CARGO_TEST_ARGS= CARGO=echo sh "$here/test_one.sh" "$2" "$3" 2>&1); rc=$?
    if [ "$rc" = "$4" ] && [ "$out" = "$5" ]; then echo "ok    $1"
    else echo "FAIL  $1: exit $rc (want $4), output: $out (want: $5)"; fails=$((fails + 1)); fi
}

module_refusal="test-one: a module path with a segment ending in integration has no unit tests here; use DIR=crates/cli GROUP=integration"
target_refusal="test-one: DIR must name a test target, not a file inside one; use DIR=crates/cli/tests/across_kits"

check "a module named integration refuses" crates/cli/src/install/integration unit 2 "$module_refusal"
check "a module ending in integration refuses" crates/cli/src/foo_integration unit 2 "$module_refusal"
check "a module under one ending in integration refuses" crates/cli/src/x_integration/y unit 2 "$module_refusal"
check "a module starting with integration runs" crates/folders/src/integration_folder unit 0 "test --manifest-path crates/folders/Cargo.toml --lib integration_folder:: -- --skip integration::"
check "a plain module runs" crates/cli/src/install unit 0 "test --manifest-path crates/cli/Cargo.toml --lib install:: -- --skip integration::"
check "a module named with a keyword runs by its raw name" crates/cli/src/symbol_verbs/move unit 0 "test --manifest-path crates/cli/Cargo.toml --lib symbol_verbs::r#move:: -- --skip integration::"
check "a keyword segment between plain ones is raw" crates/cli/src/a/type/b unit 0 "test --manifest-path crates/cli/Cargo.toml --lib a::r#type::b:: -- --skip integration::"
check "a path inside a test target refuses" crates/cli/tests/across_kits/main.rs integration 2 "$target_refusal"
check "a double slash inside a target names the target" crates/cli/tests//across_kits/main.rs integration 2 "$target_refusal"
check "a double and trailing slash runs the target" crates/cli/tests//across_kits/ integration 0 "test --manifest-path crates/cli/Cargo.toml --test across_kits"
check "a plain target runs" crates/cli/tests/across_kits integration 0 "test --manifest-path crates/cli/Cargo.toml --test across_kits"
dir_refusal="test-one: DIR must start with crates/ or be validation/rit"
check "the RIT crate runs locked" validation/rit unit 0 "test -p rit --locked"
check "a path inside the RIT crate refuses" validation/rit/tests unit 2 "$dir_refusal"
check "another validation folder refuses" validation/other unit 2 "$dir_refusal"
check "the RIT crate with a trailing slash refuses" validation/rit/ unit 2 "$dir_refusal"

[ "$fails" = 0 ] && echo "test_one_tests: all passed" || { echo "test_one_tests: $fails failed"; exit 1; }
