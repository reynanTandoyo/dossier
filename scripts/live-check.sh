#!/usr/bin/env bash
# The live check of `phase run live-check`: runs the built program for real in a throwaway
# project folder, as a person would. It never touches this repository's DOSSIER, the user's
# project register or a real server. Test data is invented.
#
#   cargo build --release && bash scripts/live-check.sh
#   DOSSIER_BIN=/path/to/dossier bash scripts/live-check.sh   # another build
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# phase 1.1.0 gives the live check a log file that is opened for appending only. On Windows the
# bash of Git cannot write to such a file, so the first echo would end this script without a word.
# Then the output goes to target/live-check.log instead.
if ! echo "live-check: start" 2>/dev/null; then
    mkdir -p "$here/target"
    exec >"$here/target/live-check.log" 2>&1
fi
bin="${DOSSIER_BIN:-}"
if [ -z "$bin" ]; then
    for candidate in "$here/target/release/dossier" "$here/target/release/dossier.exe"; do
        [ -f "$candidate" ] && bin="$candidate" && break
    done
fi
[ -n "$bin" ] && [ -f "$bin" ] || { echo "live-check: no built program; run cargo build --release" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
proj="$work/Prüf stand"            # a space and a non-ASCII letter on purpose
mkdir -p "$proj"
cd "$proj"

export DOSSIER_REGISTER="$work/projects.toml"
export DOSSIER_AGENT=anna
unset TODO_AGENT DOSSIER_ROLE SSH_CONNECTION DOSSIER_NOW

step=0
run() {
    step=$((step + 1))
    echo "[$step] dossier $*"
    "$bin" "$@" >"$work/out.txt" 2>&1 || { cat "$work/out.txt" >&2; echo "live-check: step $step failed: dossier $*" >&2; exit 1; }
}
expect() {   # expect <text>: the last output holds <text>
    grep -qF -- "$1" "$work/out.txt" || { cat "$work/out.txt" >&2; echo "live-check: step $step did not print: $1" >&2; exit 1; }
}

echo "program: $("$bin" --version)"
run init --code P-001
run people add anna --llm anna-claude
run decide "Pumps are logged once a minute" --reason "A slower log hid the spike" --topic process
run found "The spike lasted four minutes" --evidence "run 17 of the test rig" --topic process
run decide "Spikes are alarms from three minutes" --reason "Run 17 showed four minutes" --topic process --besides
run link DEC-001 FND-001
run list
expect DEC-001
expect FND-001
run show DEC-001
expect "Pumps are logged once a minute"
run search spike
expect FND-001
run check
run status
run report --html
run where
expect "Prüf stand"

# A batch writes the same entries as single commands (the snapshot of 1.10.0).
printf '%s\n' \
    '["found", "Valve 3 sticks when cold", "--topic", "process"]' \
    '["found", "Valve 4 sticks when cold", "--topic", "process"]' \
    '["link", "FND-002", "FND-003"]' > "$work/batch.txt"
run batch --from "$work/batch.txt"
run check

# A refused call names its cause in its last line (issue 5): a reader may see only that line.
refused() { # refused <arguments>: the call fails with exit code 2; its output is in out.txt
    local code=0
    step=$((step + 1))
    echo "[$step] dossier $* (refused)"
    "$bin" "$@" >"$work/out.txt" 2>&1 || code=$?
    [ "$code" = 2 ] || { cat "$work/out.txt" >&2; echo "live-check: step $step gave exit code $code, not 2" >&2; exit 1; }
}
expect_last() { # expect_last <text>: the last line of the output holds <text>
    tail -n 1 "$work/out.txt" | grep -qF -- "$1" || { cat "$work/out.txt" >&2; echo "live-check: the last line of step $step does not name: $1" >&2; exit 1; }
}
refused decide "x" --topic process --evidence "y"
expect_last "--evidence"
expect_last "--reason"
refused decide "x" --topic process --evidence "y" --json
expect_last '"ok":false'
expect_last "--evidence"
printf '%s\n' '["decide", "x", "--topic", "process"]' > "$work/bad.txt"
refused batch --from "$work/bad.txt"
expect_last "line 1: "
expect_last "--reason"

# The issues #6 to #12 (version 1.11).
absent() { # absent <text>: the last output does not hold <text>
    if grep -qF -- "$1" "$work/out.txt"; then cat "$work/out.txt" >&2; echo "live-check: step $step printed: $1" >&2; exit 1; fi
}
run --help
expect "Every day:"
expect "Records a decision and reason"
absent "The arguments of"

run assume "The pump factor is 0.8" --reason "Not measured" --topic process --code src/model.rs
run which src/model.rs --binding
expect "The pump factor is 0.8"

refused learn "x"
expect_last "--confidence <measured|simulated|experience|guess>"

run found "Writing the log in parallel made nothing faster" --dead-end --topic storage
run decide "Airports with frequent weather changes are written first on the board" --reason "Asked for" --topic airports --besides
absent "ruled out:"
run decide "The log is written in parallel" --reason "It should be faster" --topic process --besides
expect "(similar text)"

step=$((step + 1))
echo "[$step] dossier decide by an LLM without its options (refused)"
if DOSSIER_AGENT=anna-claude "$bin" decide "Pumps are logged twice a minute" --reason "x" >"$work/out.txt" 2>&1; then
    echo "live-check: step $step was not refused" >&2; exit 1
fi
head -n 1 "$work/out.txt" | grep -qF -- "--replaces <ID> or --besides" || { cat "$work/out.txt" >&2; exit 1; }
expect_last "--said-by"

# The hook prints nothing for a claim that is only text in a heredoc.
printf '%s' '{"tool_name":"Bash","tool_input":{"command":"cat > a.md <<EOF\ntodo stuck T-001\nEOF\nls"},"tool_response":{"stdout":""}}' > "$work/hook.json"
run after < "$work/hook.json"
absent "T-001"
printf '%s' '{"tool_name":"Bash","tool_input":{"command":"todo stuck T-001"},"tool_response":{"stdout":""}}' > "$work/hook.json"
run after < "$work/hook.json"
expect "T-001 was given back"

# Issue #13: a retired tool whose script was deleted is no problem of check.
mkdir -p scripts
echo "print('mesh')" > scripts/old.py
run tool add --title "Old mesh script" --type script --location scripts/old.py --section "Purpose=Checks an invented mesh."
rm scripts/old.py
step=$((step + 1))
echo "[$step] dossier check (file of a tool in force is gone)"
if "$bin" check >"$work/out.txt" 2>&1; then
    echo "live-check: step $step did not report the gone tool file" >&2; exit 1
fi
expect "TOOL-001 TOOL file is gone: scripts/old.py"
run retire TOOL-001 --reason "The script was deleted"
run check
absent "TOOL-001"

echo "live-check: ok ($step commands)"
