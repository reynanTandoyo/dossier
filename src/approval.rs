//! Approval records: a checksum of each approved entry, so that a changed entry shows as changed.
//!
//! The checksum covers the file without its `- history:` lines and without the `status`,
//! `approved`, `valid-from` and `valid-until` lines. Since D70 it also leaves out the METADATA
//! fields (a link, a tag or a topic), and its record starts with `v2:`. A record without the
//! prefix is an old one (the checksum of the old rule, `checksum_v1`); `mark` compares it with the
//! approved text kept in the snapshots.

use crate::atomic;
use crate::entry::Kind;
use crate::error::{Code, Error, Result};
use crate::hash;
use crate::snapshot;
use serde_json::{Map, Value};
use std::path::Path;

/// How an entry compares with the checksum recorded at approval.
pub enum Mark {
    Unchanged,
    Changed,
    NotRecorded,
}

/// The lines that do not count as a change.
const IGNORED_LINES: [&[u8]; 5] = [
    b"- history:",
    b"- status:",
    b"- approved:",
    b"- valid-from:",
    b"- valid-until:",
];

/// The fields that are not approved content (D70): a change of them does not make an entry
/// changed after approval. The field `code` is NOT in the list (D70 keeps it).
pub const METADATA: [&str; 7] = [
    "related",
    "refines",
    "refined-by",
    "contradicts",
    "distinct",
    "tags",
    "topic",
];

/// The file in the state folder that holds the checksums.
const FILE: &str = "approved.json";

/// The prefix of a checksum recorded with the rule of D70 (`checksum_v2`).
const V2: &str = "v2:";

/// Lessons, how-tos, tools and digests: an LLM writes them as drafts, approval records their
/// checksum.
pub fn guarded(kind: Kind) -> bool {
    matches!(kind, Kind::Lesson | Kind::Howto | Kind::Tool | Kind::Digest)
}

/// Records the checksum of an approved entry. A broken `approved.json` is refused, not replaced.
pub fn record(state: &Path, id: &str, bytes: &[u8]) -> Result<()> {
    let mut records = load(state)?;
    records.insert(key(id), Value::String(checksum_v2(bytes)));
    save(state, &records)
}

/// Forgets the recorded checksum of entry `id`. A broken `approved.json` is refused, not
/// replaced.
pub fn forget(state: &Path, id: &str) -> Result<()> {
    let mut records = load(state)?;
    records.remove(&key(id));
    save(state, &records)
}

/// Compares an entry with its recorded checksum. A broken `approved.json` records nothing. An old
/// record (no `v2:` prefix) also counts as unchanged when the approved text in the newest matching
/// snapshot has the same content as the entry (see `approved_snapshot`).
pub fn mark(state: &Path, id: &str, bytes: &[u8]) -> Mark {
    let Ok(records) = load(state) else {
        return Mark::NotRecorded;
    };
    let Some(recorded) = records.get(&key(id)) else {
        return Mark::NotRecorded;
    };
    let Some(recorded) = recorded.as_str() else {
        return Mark::Changed;
    };
    let unchanged = if recorded.starts_with(V2) {
        recorded == checksum_v2(bytes)
    } else if recorded == checksum_v1(bytes) {
        true
    } else {
        approved_snapshot(state, id, recorded)
            .is_some_and(|approved| stable_v2(&approved) == stable_v2(bytes))
    };
    if unchanged {
        Mark::Unchanged
    } else {
        Mark::Changed
    }
}

/// The checksum of an old record: the rule before D70, which counts the metadata fields too.
fn checksum_v1(bytes: &[u8]) -> String {
    hash::sha256_hex(&stable_v1(bytes))
}

/// The checksum recorded now: the `v2:` prefix and the hash of the part of the entry that counts.
fn checksum_v2(bytes: &[u8]) -> String {
    format!("{V2}{}", hash::sha256_hex(&stable_v2(bytes)))
}

/// The entry text without the ignored lines, with every CRLF turned into LF (the rule of
/// `checksum_v1`).
fn stable_v1(bytes: &[u8]) -> Vec<u8> {
    strip(bytes, |line| {
        IGNORED_LINES.iter().any(|prefix| line.starts_with(prefix))
    })
}

/// The entry text as `stable_v1`, and without the lines of the METADATA fields (D70).
fn stable_v2(bytes: &[u8]) -> Vec<u8> {
    strip(bytes, |line| {
        IGNORED_LINES.iter().any(|prefix| line.starts_with(prefix))
            || METADATA
                .iter()
                .any(|field| line.starts_with(format!("- {field}:").as_bytes()))
    })
}

/// The entry text without the lines that `ignored` takes, with every CRLF turned into LF.
fn strip(bytes: &[u8], ignored: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for line in bytes.split_inclusive(|&byte| byte == b'\n') {
        if ignored(line) {
            continue;
        }
        match line.strip_suffix(b"\r\n") {
            Some(body) => {
                out.extend_from_slice(body);
                out.push(b'\n');
            }
            None => out.extend_from_slice(line),
        }
    }
    out
}

/// The approved text of entry `id` for an old record `recorded`: the bytes of the newest snapshot
/// whose `checksum_v1` is `recorded`. A snapshot that cannot be read does not count.
fn approved_snapshot(state: &Path, id: &str, recorded: &str) -> Option<Vec<u8>> {
    let snaps = snapshot::list(state, id).ok()?;
    snaps.iter().rev().find_map(|snap| {
        let bytes = snapshot::load(state, id, snap.n).ok()?;
        (checksum_v1(&bytes) == recorded).then_some(bytes)
    })
}

/// The key of an entry in the file: its ID in upper case.
fn key(id: &str) -> String {
    id.to_uppercase()
}

/// The recorded checksums. A missing file is an empty object. A file that cannot be read or is
/// not a JSON object is Code::Parse, so that nothing overwrites it.
fn load(state: &Path) -> Result<Map<String, Value>> {
    let path = state.join(FILE);
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| broken(&path)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(_) => Err(broken(&path)),
    }
}

/// The refusal for a broken `approved.json` at `path`.
fn broken(path: &Path) -> Error {
    Error::new(
        Code::Parse,
        format!(
            "{}: not a valid approved.json; fix or delete it",
            path.display()
        ),
    )
}

/// Writes the checksums as one line.
fn save(state: &Path, records: &Map<String, Value>) -> Result<()> {
    let mut text =
        serde_json::to_string(records).map_err(|error| Error::new(Code::Io, error.to_string()))?;
    text.push('\n');
    atomic::replace(&state.join(FILE), text.as_bytes(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An approved lesson, with LF endings.
    fn entry() -> String {
        [
            "<!-- dossier-format: 1 -->",
            "# LES-031 · Warm the cache first",
            "",
            "- kind: lesson",
            "- status: approved",
            "- created: 2026-11-20T14:03:27+01:00",
            "- author: anna",
            "- approved: 2026-11-20T14:03:27+01:00 by anna",
            "- valid-from: 2026-11-20T14:03:27+01:00",
            "- history: 2026-11-20T14:03:27+01:00 anna: created",
            "- history: 2026-11-20T14:03:27+01:00 anna: approved",
            "",
            "## Statement",
            "",
            "The cache must be warm before the first run.",
            "",
        ]
        .join("\n")
    }

    fn file(state: &Path) -> std::path::PathBuf {
        state.join(FILE)
    }

    #[test]
    fn record_then_mark_is_unchanged() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        assert!(matches!(
            mark(state.path(), "LES-031", entry().as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn ids_are_kept_in_upper_case_and_found_in_any_case() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "les-031", entry().as_bytes()).unwrap();
        let text = std::fs::read_to_string(file(state.path())).unwrap();
        let records: Map<String, Value> = serde_json::from_str(&text).unwrap();
        assert!(records.contains_key("LES-031"), "{text}");
        assert!(matches!(
            mark(state.path(), "Les-031", entry().as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn history_status_and_approval_lines_do_not_count() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        let changed = entry()
            .replace("- status: approved", "- status: retired")
            .replace(
                "- approved: 2026-11-20T14:03:27+01:00 by anna",
                "- approved: 2026-11-21T09:00:00+01:00 by ben",
            )
            .replace(
                "- valid-from: 2026-11-20T14:03:27+01:00\n",
                "- valid-from: 2026-11-20T14:03:27+01:00\n- valid-until: 2026-11-21T09:00:00+01:00\n",
            )
            .replace(
                "- history: 2026-11-20T14:03:27+01:00 anna: approved",
                "- history: 2026-11-20T14:03:27+01:00 anna: approved\n- history: 2026-11-21T09:00:00+01:00 ben: retired",
            );
        assert_ne!(changed, entry());
        assert!(matches!(
            mark(state.path(), "LES-031", changed.as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn crlf_endings_do_not_count() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        let windows = entry().replace('\n', "\r\n");
        assert!(matches!(
            mark(state.path(), "LES-031", windows.as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn a_changed_word_in_a_section_is_changed() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        let changed = entry().replace("must be warm", "must be cold");
        assert!(matches!(
            mark(state.path(), "LES-031", changed.as_bytes()),
            Mark::Changed
        ));
    }

    #[test]
    fn a_changed_title_is_changed() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        let changed = entry().replace("Warm the cache first", "Warm the cache early");
        assert!(matches!(
            mark(state.path(), "LES-031", changed.as_bytes()),
            Mark::Changed
        ));
    }

    #[test]
    fn an_entry_that_was_never_recorded_is_not_recorded() {
        let state = tempfile::tempdir().unwrap();
        assert!(matches!(
            mark(state.path(), "LES-031", entry().as_bytes()),
            Mark::NotRecorded
        ));
    }

    /// File texts that are not a JSON object.
    const BROKEN: [&str; 4] = ["[\"LES-031\"]", "null", "{\"LES-031\": ", ""];

    /// The refusal of a broken file at `path`.
    fn assert_refused(error: &Error, path: &Path) {
        assert_eq!(error.code, Code::Parse, "{}", error.message);
        assert_eq!(
            error.message,
            format!(
                "{}: not a valid approved.json; fix or delete it",
                path.display()
            )
        );
    }

    #[test]
    fn mark_treats_a_broken_file_as_nothing_recorded() {
        for broken in BROKEN {
            let state = tempfile::tempdir().unwrap();
            std::fs::write(file(state.path()), broken).unwrap();
            assert!(matches!(
                mark(state.path(), "LES-031", entry().as_bytes()),
                Mark::NotRecorded
            ));
        }
    }

    #[test]
    fn record_refuses_a_broken_file_and_leaves_it_unchanged() {
        for broken in BROKEN {
            let root = tempfile::tempdir().unwrap();
            let state = root.path().join("Projekt Übersicht");
            std::fs::create_dir(&state).unwrap();
            std::fs::write(file(&state), broken).unwrap();
            let error = record(&state, "LES-031", entry().as_bytes()).unwrap_err();
            assert_refused(&error, &file(&state));
            assert_eq!(std::fs::read_to_string(file(&state)).unwrap(), broken);
        }
    }

    #[test]
    fn forget_refuses_a_broken_file_and_leaves_it_unchanged() {
        for broken in BROKEN {
            let state = tempfile::tempdir().unwrap();
            std::fs::write(file(state.path()), broken).unwrap();
            let error = forget(state.path(), "LES-031").unwrap_err();
            assert_refused(&error, &file(state.path()));
            assert_eq!(std::fs::read_to_string(file(state.path())).unwrap(), broken);
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_is_refused_and_kept() {
        let state = tempfile::tempdir().unwrap();
        // A folder where the file should be: it cannot be read as a file.
        std::fs::create_dir(file(state.path())).unwrap();
        let error = record(state.path(), "LES-031", entry().as_bytes()).unwrap_err();
        assert_refused(&error, &file(state.path()));
        let error = forget(state.path(), "LES-031").unwrap_err();
        assert_refused(&error, &file(state.path()));
        assert!(file(state.path()).is_dir());
        assert!(matches!(
            mark(state.path(), "LES-031", entry().as_bytes()),
            Mark::NotRecorded
        ));
    }

    #[test]
    fn a_missing_file_is_an_empty_object() {
        let state = tempfile::tempdir().unwrap();
        forget(state.path(), "LES-031").unwrap();
        assert_eq!(std::fs::read_to_string(file(state.path())).unwrap(), "{}\n");
    }

    #[test]
    fn forget_gives_not_recorded() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        forget(state.path(), "LES-031").unwrap();
        assert!(matches!(
            mark(state.path(), "LES-031", entry().as_bytes()),
            Mark::NotRecorded
        ));
    }

    #[test]
    fn forget_keeps_the_other_records() {
        let state = tempfile::tempdir().unwrap();
        let other = entry().replace("LES-031", "LES-032");
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        record(state.path(), "LES-032", other.as_bytes()).unwrap();
        forget(state.path(), "LES-031").unwrap();
        assert!(matches!(
            mark(state.path(), "LES-032", other.as_bytes()),
            Mark::Unchanged
        ));
        assert!(matches!(
            mark(state.path(), "LES-031", entry().as_bytes()),
            Mark::NotRecorded
        ));
    }

    #[test]
    fn the_file_is_one_line_and_is_created_in_a_folder_that_does_not_exist() {
        let root = tempfile::tempdir().unwrap();
        let state = root.path().join("Projekt Übersicht").join(".state");
        record(&state, "LES-031", entry().as_bytes()).unwrap();
        let text = std::fs::read_to_string(file(&state)).unwrap();
        assert!(text.ends_with('\n'), "{text:?}");
        assert_eq!(text.matches('\n').count(), 1, "{text:?}");
        assert!(matches!(
            mark(&state, "LES-031", entry().as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn stable_v1_drops_the_ignored_lines_and_turns_crlf_into_lf() {
        assert_eq!(
            stable_v1(b"# T\r\n- status: draft\r\n- history: t anna: created\r\n\r\nBody\r\n"),
            b"# T\n\nBody\n".to_vec()
        );
    }

    #[test]
    fn stable_v2_also_drops_the_metadata_lines_but_keeps_code() {
        let text = b"# T\r\n- related: DEC-001\r\n- refined-by: DEC-002\r\n- tags: a, b\r\n\
            - topic: t\r\n- code: src/x.rs\r\n- status: draft\r\n\r\nBody\r\n";
        assert_eq!(stable_v2(text), b"# T\n- code: src/x.rs\n\nBody\n".to_vec());
    }

    /// The entry with the lines `extra` put after its `- kind:` line.
    fn with_lines(extra: &str) -> String {
        entry().replace("- kind: lesson\n", &format!("- kind: lesson\n{extra}"))
    }

    /// Writes approved.json with an old record of `bytes` for LES-031: the checksum of the rule
    /// before D70, without the `v2:` prefix.
    fn write_old_record(state: &Path, bytes: &[u8]) {
        let text = format!("{{\"LES-031\":\"{}\"}}\n", checksum_v1(bytes));
        std::fs::write(file(state), text).unwrap();
    }

    #[test]
    fn a_new_record_starts_with_v2() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        let text = std::fs::read_to_string(file(state.path())).unwrap();
        let records: Map<String, Value> = serde_json::from_str(&text).unwrap();
        let recorded = records["LES-031"].as_str().unwrap();
        assert!(recorded.starts_with("v2:"), "{recorded}");
    }

    #[test]
    fn added_related_tags_and_topic_lines_do_not_count() {
        let state = tempfile::tempdir().unwrap();
        record(state.path(), "LES-031", entry().as_bytes()).unwrap();
        let linked = with_lines(
            "- related: LES-032\n- refines: DEC-001\n- refined-by: DEC-002\n\
             - contradicts: FND-003\n- distinct: FND-004\n- tags: cache, warm-up\n- topic: cache\n",
        );
        assert_ne!(linked, entry());
        assert!(matches!(
            mark(state.path(), "LES-031", linked.as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn changed_related_tags_and_topic_lines_do_not_count() {
        let state = tempfile::tempdir().unwrap();
        let before = with_lines("- related: LES-032\n- tags: cache\n- topic: old\n");
        record(state.path(), "LES-031", before.as_bytes()).unwrap();
        let changed = with_lines("- related: LES-033, LES-034\n- tags: warm-up\n- topic: new\n");
        assert_ne!(changed, before);
        assert!(matches!(
            mark(state.path(), "LES-031", changed.as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn a_changed_code_line_is_changed() {
        let state = tempfile::tempdir().unwrap();
        let before = with_lines("- code: src/approval.rs\n");
        record(state.path(), "LES-031", before.as_bytes()).unwrap();
        let changed = with_lines("- code: src/snapshot.rs\n");
        assert!(matches!(
            mark(state.path(), "LES-031", changed.as_bytes()),
            Mark::Changed
        ));
    }

    #[test]
    fn an_old_record_of_an_entry_that_is_only_linked_is_changed_without_a_snapshot() {
        let state = tempfile::tempdir().unwrap();
        write_old_record(state.path(), entry().as_bytes());
        assert!(matches!(
            mark(state.path(), "LES-031", entry().as_bytes()),
            Mark::Unchanged
        ));
        let linked = with_lines("- related: LES-032\n");
        assert!(matches!(
            mark(state.path(), "LES-031", linked.as_bytes()),
            Mark::Changed
        ));
    }

    #[test]
    fn an_old_record_of_a_linked_entry_is_unchanged_when_a_snapshot_holds_the_approved_text() {
        let state = tempfile::tempdir().unwrap();
        write_old_record(state.path(), entry().as_bytes());
        snapshot::save(
            state.path(),
            "LES-031",
            entry().as_bytes(),
            "2026-11-21T10:15:00+01:00",
            "anna",
            "link",
        )
        .unwrap();
        let linked = with_lines("- related: LES-032\n- tags: cache\n- topic: cache\n");
        assert!(matches!(
            mark(state.path(), "LES-031", linked.as_bytes()),
            Mark::Unchanged
        ));
    }

    #[test]
    fn an_old_record_with_a_changed_section_is_changed_even_with_the_approved_text_as_snapshot() {
        let state = tempfile::tempdir().unwrap();
        write_old_record(state.path(), entry().as_bytes());
        snapshot::save(
            state.path(),
            "LES-031",
            entry().as_bytes(),
            "2026-11-21T10:15:00+01:00",
            "anna",
            "set",
        )
        .unwrap();
        let changed = with_lines("- related: LES-032\n").replace("must be warm", "must be cold");
        assert!(matches!(
            mark(state.path(), "LES-031", changed.as_bytes()),
            Mark::Changed
        ));
    }

    #[test]
    fn lessons_howtos_tools_and_digests_are_guarded_and_the_other_kinds_are_not() {
        for kind in Kind::all() {
            let expected = matches!(kind, Kind::Lesson | Kind::Howto | Kind::Tool | Kind::Digest);
            assert_eq!(guarded(kind), expected, "{}", kind.name());
        }
        assert!(guarded(Kind::Howto));
        assert!(guarded(Kind::Digest));
        assert!(!guarded(Kind::Usage));
    }
}
