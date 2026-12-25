#!/usr/bin/env bash
# Runs the whole test suite (the same tests as `cargo test --all-features`) in a shorter time:
# builds once, then runs the test files in groups at the same time. tests/perf.rs measures
# times, so it runs alone at the end. JOBS sets the number of groups (default 4).
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

jobs="${JOBS:-4}"
logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT

cargo test --all-features --no-run --quiet || exit 1

# Every file of tests/ is dealt to a group, so a new test file is never forgotten.
groups=()
i=0
for file in tests/*.rs; do
    name="$(basename "$file" .rs)"
    [ "$name" = perf ] && continue
    groups[i % jobs]="${groups[i % jobs]:-} --test $name"
    i=$((i + 1))
done

pids=()
names=()
start() { # start <name> <arguments of cargo test>
    local name="$1"
    shift
    cargo test --all-features --no-fail-fast "$@" >"$logs/$name" 2>&1 &
    pids+=("$!")
    names+=("$name")
}
start units --lib --bins
start doc --doc
for g in "${!groups[@]}"; do
    # shellcheck disable=SC2086 # the group is a list of arguments
    start "group-$g" ${groups[g]}
done

failed=0
finish() {
    local n
    for n in "${!pids[@]}"; do
        if ! wait "${pids[n]}"; then
            failed=1
            echo "=== ${names[n]} failed"
            grep -v '\.\.\. ok$' "$logs/${names[n]}"
        fi
    done
    pids=()
    names=()
}
finish
if [ -f tests/perf.rs ]; then
    start perf --test perf
    finish
fi

cat "$logs"/* | awk '/^test result:/ { p += $4; f += $6; s += $8 }
    END { printf "tests: %d passed, %d failed, %d ignored\n", p, f, s; if (p == 0) exit 1 }' || failed=1
exit "$failed"
