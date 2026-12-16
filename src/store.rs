//! Reading the entry files of a dossier.

use crate::entry::{Entry, Kind};
use crate::error::{Code, Error, Result};
use crate::paths;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// One entry file as it was read: where it is, its exact bytes, and the parsed entry.
#[derive(Clone)]
pub struct Item {
    pub path: PathBuf,
    pub raw: Vec<u8>,
    pub entry: Entry,
}

/// What the process keeps of a file it read: its length and modified time when it was read, and
/// the item.
type Cached = (u64, Option<SystemTime>, Item);

/// The items read in this process, by full path (`all` fills and trims it, `forget` empties one
/// path of it).
static CACHE: OnceLock<Mutex<HashMap<PathBuf, Cached>>> = OnceLock::new();

/// The process cache. A poisoned mutex gives None: the files are then read as without a cache.
fn cache() -> Option<std::sync::MutexGuard<'static, HashMap<PathBuf, Cached>>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().ok()
}

/// The entries of a dossier as of one full read, kept for the length of a run that trusts it (a
/// batch), and patched by `forget` after each change that `tx` makes (issue #2).
struct Snapshot {
    dossier: PathBuf,
    items: Vec<Item>,
    warnings: Vec<String>,
    /// The length of journal.jsonl when the snapshot was last known to be current: every change of
    /// an entry appends to it, so another writer shows as a longer journal.
    journal: Option<u64>,
}

/// The snapshot of the run, if it trusts one.
static SNAPSHOT: Mutex<Option<Snapshot>> = Mutex::new(None);

/// Which dossiers this run trusts a snapshot for (see `trust_snapshot`): None, any, or one.
static TRUSTING: Mutex<Trust> = Mutex::new(Trust::Nothing);

/// The scope of the trust in a snapshot.
#[derive(Clone, PartialEq)]
enum Trust {
    Nothing,
    Any,
    /// One dossier only, so that tests of this module do not change what the other tests read.
    #[cfg(test)]
    Only(PathBuf),
}

/// Whether this run trusts a snapshot of `dossier`.
#[cfg_attr(not(test), allow(unused_variables))]
fn trusts(dossier: &Path) -> bool {
    TRUSTING.lock().is_ok_and(|trust| match &*trust {
        Trust::Nothing => false,
        Trust::Any => true,
        #[cfg(test)]
        Trust::Only(only) => only == dossier,
    })
}

/// What `trust_snapshot` gives back: while it lives, `all` and `with_all` keep the entries they
/// read and `tx` patches them after each change, so a command does not read the whole dossier
/// again. Dropping it ends that and drops the snapshot.
pub struct Trusting(());

/// Makes this run keep a snapshot of the entries, for a batch of commands in one process. A change
/// that another process makes meanwhile through `tx` is noticed (`verify`); a file that someone
/// edits by hand meanwhile is not, which the rules of the dossier do not allow anyway, and `tx`
/// still refuses to overwrite a file that is not as it was read.
pub fn trust_snapshot() -> Trusting {
    set_trust(Trust::Any)
}

/// `trust_snapshot` for one dossier.
#[cfg(test)]
fn trust_snapshot_of(dossier: &Path) -> Trusting {
    set_trust(Trust::Only(dossier.to_path_buf()))
}

fn set_trust(trust: Trust) -> Trusting {
    if let Ok(mut current) = TRUSTING.lock() {
        *current = trust;
    }
    Trusting(())
}

impl Drop for Trusting {
    fn drop(&mut self) {
        if let Ok(mut current) = TRUSTING.lock() {
            *current = Trust::Nothing;
        }
        if let Ok(mut snapshot) = SNAPSHOT.lock() {
            *snapshot = None;
        }
    }
}

/// The length of the journal of `dossier`, None when it cannot be read.
fn journal_len(dossier: &Path) -> Option<u64> {
    std::fs::metadata(dossier.join(".state").join("journal.jsonl"))
        .ok()
        .map(|data| data.len())
}

/// Drops the snapshot of `dossier` when its journal is not the length it was when the snapshot was
/// last current: another process changed an entry since. `tx` calls it once it holds the lock.
pub fn verify(dossier: &Path) {
    if !trusts(dossier) {
        return;
    }
    if let Ok(mut snapshot) = SNAPSHOT.lock()
        && snapshot
            .as_ref()
            .is_some_and(|kept| kept.dossier == dossier && kept.journal != journal_len(dossier))
    {
        *snapshot = None;
    }
}

/// Records the journal of `dossier` as the length the snapshot is current for. `tx` calls it after
/// it has written its changes and their journal lines.
pub fn note_journal(dossier: &Path) {
    if let Ok(mut snapshot) = SNAPSHOT.lock()
        && let Some(kept) = snapshot.as_mut()
        && kept.dossier == dossier
    {
        kept.journal = journal_len(dossier);
    }
}

/// Removes one path from the cache of items read in this process, and brings the snapshot to the
/// new state of the file. `tx` calls it after it writes or removes a file, so that the next `all`
/// reads that file again.
pub fn forget(path: &Path) {
    forget_cached(path);
    patch(path);
}

/// Removes one path from the cache of items read in this process only. `scan` uses it, and it
/// runs while the snapshot is locked, so it must not touch the snapshot.
fn forget_cached(path: &Path) {
    if let Some(mut cache) = cache() {
        cache.remove(path);
    }
}

/// Brings the snapshot, when there is one, to the state of the file at `path`: the item of the
/// path is taken out and, when the file is there, read and put at its place in the order of `all`.
/// A file that does not read gives up the snapshot, so that the next `all` makes the warning.
/// Only a `.md` file directly inside the folder of a kind is part of a snapshot.
fn patch(path: &Path) {
    let Ok(mut guard) = SNAPSHOT.lock() else {
        return;
    };
    let Some(kept) = guard.as_mut() else {
        return;
    };
    let in_a_kind_folder = path.extension().is_some_and(|extension| extension == "md")
        && path.parent().is_some_and(|parent| {
            Kind::all()
                .iter()
                .any(|kind| kept.dossier.join(kind.folder()) == parent)
        });
    if !in_a_kind_folder {
        return;
    }
    kept.items.retain(|item| item.path != path);
    let own_warning = format!("{}: ", path.display());
    kept.warnings
        .retain(|warning| !warning.starts_with(&own_warning));
    if !path.is_file() {
        return;
    }
    match read_item(path) {
        Ok(item) => {
            let key = (id_key(&item.entry.id()), item.path.clone());
            let at = kept
                .items
                .partition_point(|other| (id_key(&other.entry.id()), other.path.clone()) < key);
            kept.items.insert(at, item);
        }
        Err(_) => *guard = None,
    }
}

/// Runs `f` on every entry file of the dossier and the warnings, as `all` gives them, without
/// copying them when the run keeps a snapshot. `f` must not call into this module.
pub fn with_all<R>(dossier: &Path, f: impl FnOnce(&[Item], &[String]) -> R) -> R {
    if trusts(dossier)
        && let Ok(mut guard) = SNAPSHOT.lock()
    {
        if guard.as_ref().is_none_or(|kept| kept.dossier != dossier) {
            let (items, warnings) = scan(dossier);
            *guard = Some(Snapshot {
                dossier: dossier.to_path_buf(),
                items,
                warnings,
                journal: journal_len(dossier),
            });
        }
        if let Some(kept) = guard.as_ref() {
            return f(&kept.items, &kept.warnings);
        }
    }
    let (items, warnings) = scan(dossier);
    f(&items, &warnings)
}

/// Every entry file of the dossier, sorted by ID (see `scan`). With a snapshot (`trust_snapshot`)
/// it is a copy of the snapshot, without reading the folders.
pub fn all(dossier: &Path) -> (Vec<Item>, Vec<String>) {
    with_all(dossier, |items, warnings| {
        (items.to_vec(), warnings.to_vec())
    })
}

/// Reads every entry file of the dossier, sorted by ID: by the number after the prefix, an ID with no
/// number last, then by prefix. Only the files directly inside each kind's folder whose name ends
/// with `.md` are read, and a missing folder is empty. A file that cannot be read, is not UTF-8 or
/// fails to parse is skipped and gives the warning `<path>: <message>`; the message of a parse
/// error starts with `line <n>: `. A file whose length and modified time are those of the last
/// time this process read it is not read again.
fn scan(dossier: &Path) -> (Vec<Item>, Vec<String>) {
    let mut warnings = Vec::new();
    let mut found: Vec<(PathBuf, Option<Stamp>)> = Vec::new();
    let mut folders = HashSet::new();
    for kind in Kind::all() {
        let folder = dossier.join(kind.folder());
        folders.insert(folder.clone());
        let listing = match std::fs::read_dir(&folder) {
            Ok(listing) => listing,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                warnings.push(format!("{}: {error}", folder.display()));
                continue;
            }
        };
        for dir_entry in listing {
            match dir_entry {
                Ok(dir_entry) => {
                    let path = dir_entry.path();
                    let name = dir_entry.file_name().to_string_lossy().into_owned();
                    if name.ends_with(".md") {
                        // The metadata of a listed file costs no system call on Windows, while
                        // `Path::is_file` costs one for each of thousands of files.
                        match dir_entry.metadata() {
                            Ok(data) if data.is_file() => found.push((path, stamp(&data))),
                            Ok(data) if data.file_type().is_symlink() && path.is_file() => {
                                found.push((path, None));
                            }
                            Err(_) if path.is_file() => found.push((path, None)),
                            Ok(_) | Err(_) => {}
                        }
                    }
                }
                Err(error) => warnings.push(format!("{}: {error}", folder.display())),
            }
        }
    }
    // The order of the warnings does not depend on the order the system lists folders in.
    found.sort();

    // The paths of these folders that are not there any more leave the cache.
    if let Some(mut cache) = cache() {
        let seen: HashSet<&Path> = found.iter().map(|(path, _)| path.as_path()).collect();
        cache.retain(|path, _| {
            seen.contains(path.as_path())
                || path.parent().is_none_or(|parent| !folders.contains(parent))
        });
    }

    let mut items = Vec::new();
    for read in read_all(&found) {
        match read {
            Ok(item) => items.push(item),
            Err(warning) => warnings.push(warning),
        }
    }
    items.sort_by_cached_key(|item| (id_key(&item.entry.id()), item.path.clone()));
    (items, warnings)
}

/// From this many files on, the files are read on several threads.
const PARALLEL_FROM: usize = 512;

/// The result of `read_cached` for each of `found`, in the same order. Thousands of files are
/// read on one thread per core: opening and parsing a file takes the same time for each, and the
/// disk answers several at once. A thread that fails is run again on this one.
fn read_all(found: &[(PathBuf, Option<Stamp>)]) -> Vec<std::result::Result<Item, String>> {
    let one_by_one = |part: &[(PathBuf, Option<Stamp>)]| -> Vec<std::result::Result<Item, String>> {
        part.iter()
            .map(|(path, stamp)| read_cached(path, *stamp))
            .collect()
    };
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get());
    if threads < 2 || found.len() < PARALLEL_FROM {
        return one_by_one(found);
    }
    let size = found.len().div_ceil(threads.min(16));
    std::thread::scope(|scope| {
        let handles: Vec<_> = found
            .chunks(size)
            .map(|part| (part, scope.spawn(move || one_by_one(part))))
            .collect();
        handles
            .into_iter()
            .flat_map(|(part, handle)| handle.join().unwrap_or_else(|_| one_by_one(part)))
            .collect()
    })
}

/// The length and modified time of a file, taken before it is read.
type Stamp = (u64, Option<SystemTime>);

/// The stamp of a file from its metadata. None for a link: its target can change without the
/// link changing.
fn stamp(metadata: &std::fs::Metadata) -> Option<Stamp> {
    if metadata.is_symlink() {
        None
    } else {
        Some((metadata.len(), metadata.modified().ok()))
    }
}

/// The item of the file at `path`: a clone of the cached one when the cache holds the path with
/// this stamp, else the file read and, when it has a stamp, kept. A file that fails to read leaves
/// the cache.
fn read_cached(path: &Path, stamp: Option<Stamp>) -> std::result::Result<Item, String> {
    let Some((len, modified)) = stamp else {
        forget_cached(path);
        return read_item(path);
    };
    if let Some(cache) = cache()
        && let Some((cached_len, cached_modified, item)) = cache.get(path)
        && *cached_len == len
        && *cached_modified == modified
    {
        return Ok(item.clone());
    }
    match read_item(path) {
        Ok(item) => {
            if let Some(mut cache) = cache() {
                cache.insert(path.to_path_buf(), (len, modified, item.clone()));
            }
            Ok(item)
        }
        Err(warning) => {
            forget_cached(path);
            Err(warning)
        }
    }
}

/// By ID, with or without a place prefix (`P-017:DEC-012`), any case. Code::NotFound. The file
/// named after the ID is read first (see `named_after`); every file of the dossier is read, as
/// `all` reads them, only when that does not settle it. When two files give the same ID, the
/// first of them in the order of `all` is returned.
pub fn get(dossier: &Path, id: &str) -> Result<Item> {
    let wanted = id
        .rsplit_once(':')
        .map_or(id, |(_, rest)| rest)
        .to_uppercase();
    // With a snapshot the item is taken from it, as the first of its ID in the order of `all`;
    // without one the file named after the ID is read first.
    if !trusts(dossier)
        && let Some(item) = named_after(dossier, &wanted)
    {
        return Ok(item);
    }
    with_all(dossier, |items, _| {
        items.iter().find(|item| item.entry.id() == wanted).cloned()
    })
    .ok_or_else(|| Error::new(Code::NotFound, format!("no entry {wanted}")))
}

/// The one file that is named after `wanted` (`<ID>-<slug>.md` or `<ID>.md`, in upper case
/// compared), in the folder of the kind of `wanted`, and has that ID. None in every other case:
/// no kind, no folder, no such file, a file that fails to read, or more than one match.
fn named_after(dossier: &Path, wanted: &str) -> Option<Item> {
    let kind = Kind::of_id(wanted)?;
    let listing = std::fs::read_dir(dossier.join(kind.folder())).ok()?;
    let dashed = format!("{wanted}-");
    let exact = format!("{wanted}.MD");
    let mut candidates = Vec::new();
    for dir_entry in listing {
        let dir_entry = dir_entry.ok()?;
        let path = dir_entry.path();
        let name = dir_entry.file_name().to_string_lossy().into_owned();
        let upper = name.to_uppercase();
        // The name is compared first: `is_file` is a system call, and a folder holds thousands.
        if name.ends_with(".md")
            && (upper.starts_with(dashed.as_str()) || upper == exact)
            && path.is_file()
        {
            candidates.push(path);
        }
    }
    let mut matches = Vec::new();
    for path in candidates {
        let item = read_item(&path).ok()?;
        if item.entry.id() == wanted {
            matches.push(item);
        }
    }
    if matches.len() == 1 {
        matches.pop()
    } else {
        None
    }
}

/// The path of the file of an entry with this kind, ID and title: `<folder>/<ID>-<slug>.md`
/// (format.md §4).
pub fn path_for(dossier: &Path, kind: Kind, id: &str, title: &str) -> PathBuf {
    dossier
        .join(kind.folder())
        .join(format!("{id}-{}.md", paths::slug(title)))
}

/// Reads and parses one entry file. The error is the warning for that file.
fn read_item(path: &Path) -> std::result::Result<Item, String> {
    let raw = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let text = std::str::from_utf8(&raw).map_err(|_| format!("{}: not UTF-8", path.display()))?;
    let entry =
        Entry::parse(text).map_err(|error| format!("{}: {}", path.display(), error.message))?;
    Ok(Item {
        path: path.to_path_buf(),
        raw,
        entry,
    })
}

/// The sort key of an ID: the number after the prefix (an ID with no number sorts last), then
/// the prefix.
fn id_key(id: &str) -> (bool, u64, String) {
    let (prefix, rest) = id.split_once('-').unwrap_or((id, ""));
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    match digits.parse::<u64>() {
        Ok(number) => (false, number, prefix.to_string()),
        Err(_) => (true, 0, prefix.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    /// A dossier folder with its four kind folders. It sits in a temporary folder whose name has
    /// a space and a non-ASCII letter, so that the paths of the tests have both.
    fn dossier() -> (TempDir, PathBuf) {
        let temp = tempfile::tempdir().expect("temporary folder");
        let dossier = temp.path().join("Prüf stand").join("DOSSIER");
        for kind in Kind::all() {
            fs::create_dir_all(dossier.join(kind.folder())).expect("kind folder");
        }
        (temp, dossier)
    }

    /// Writes a file at a path relative to the dossier, given with `/`, and returns its full path
    /// with the separators of this system. Folders on the way are created.
    fn put(dossier: &Path, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = relative
            .split('/')
            .fold(dossier.to_path_buf(), |path, part| path.join(part));
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("folder");
        }
        fs::write(&path, bytes).expect("write test file");
        path
    }

    /// An entry file in the form of format.md §1, with an invented statement.
    fn entry_text(heading: &str, kind: &str) -> String {
        format!(
            "<!-- dossier-format: 1 -->\n# {heading}\n\n- kind: {kind}\n- status: approved\n- created: 2026-11-20T09:00:00+01:00\n- author: tess\n\n## Statement\n\nA statement written for a test.\n"
        )
    }

    #[test]
    fn all_reads_every_folder_in_id_order() {
        let (_temp, dossier) = dossier();
        let files = [
            (
                "decisions/DEC-1000-four-digits.md",
                "DEC-1000 · Four digits",
                "decision",
            ),
            (
                "decisions/DEC-999-three-digits.md",
                "DEC-999 · Three digits",
                "decision",
            ),
            ("decisions/DEC-011-größe.md", "DEC-011 · Größe", "decision"),
            (
                "decisions/DEC-002-second.md",
                "DEC-002 · Second",
                "decision",
            ),
            ("decisions/misc.md", "DEC · Without a number", "decision"),
            (
                "findings/FND-001-finding.md",
                "FND-001 · A finding",
                "finding",
            ),
            ("lessons/LES-001-lesson.md", "LES-001 · A lesson", "lesson"),
            (
                "assumptions/ASM-001-assumption.md",
                "ASM-001 · An assumption",
                "assumption",
            ),
        ];
        for (relative, heading, kind) in files {
            put(&dossier, relative, entry_text(heading, kind).as_bytes());
        }

        let (items, warnings) = all(&dossier);

        assert!(warnings.is_empty(), "{warnings:?}");
        let ids: Vec<String> = items.iter().map(|item| item.entry.id()).collect();
        assert_eq!(
            ids,
            [
                "ASM-001", "FND-001", "LES-001", "DEC-002", "DEC-011", "DEC-999", "DEC-1000", "DEC"
            ]
        );
        assert_eq!(items[3].path, dossier.join("decisions/DEC-002-second.md"));
        for item in &items {
            assert_eq!(
                item.raw,
                item.entry.text().as_bytes(),
                "{}",
                item.entry.id()
            );
        }
    }

    #[test]
    fn a_broken_file_gives_a_warning_and_the_others_still_load() {
        let (_temp, dossier) = dossier();
        let good = put(
            &dossier,
            "decisions/DEC-001-good.md",
            entry_text("DEC-001 · Good", "decision").as_bytes(),
        );
        let no_heading = put(
            &dossier,
            "decisions/DEC-002-broken.md",
            b"<!-- dossier-format: 1 -->\nthis file has no heading\n",
        );
        let not_utf8 = put(
            &dossier,
            "findings/FND-003-bytes.md",
            b"# FND-003 \xff\xfe\n",
        );

        let (items, warnings) = all(&dossier);

        let ids: Vec<String> = items.iter().map(|item| item.entry.id()).collect();
        assert_eq!(ids, ["DEC-001"]);
        assert_eq!(items[0].path, good);
        assert_eq!(
            warnings,
            [
                format!("{}: line 2: no heading", no_heading.display()),
                format!("{}: not UTF-8", not_utf8.display()),
            ]
        );
    }

    #[test]
    fn only_md_files_directly_inside_a_kind_folder_are_read() {
        let (_temp, dossier) = dossier();
        put(&dossier, "decisions/notes.txt", b"not an entry\n");
        put(
            &dossier,
            "decisions/DEC-003-leftover.md.tmp-4242",
            entry_text("DEC-003 · Leftover", "decision").as_bytes(),
        );
        put(
            &dossier,
            "decisions/archive/DEC-004-nested.md",
            entry_text("DEC-004 · Nested", "decision").as_bytes(),
        );
        put(&dossier, "dossier.toml", b"format = 1\ncode = \"P-001\"\n");
        fs::create_dir_all(dossier.join("decisions/DEC-006-folder.md")).expect("a folder");
        put(
            &dossier,
            "decisions/DEC-005-real.md",
            entry_text("DEC-005 · Real", "decision").as_bytes(),
        );

        let (items, warnings) = all(&dossier);

        let ids: Vec<String> = items.iter().map(|item| item.entry.id()).collect();
        assert_eq!(ids, ["DEC-005"]);
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn a_missing_folder_or_dossier_is_empty_without_a_warning() {
        let (_temp, dossier) = dossier();
        fs::remove_dir(dossier.join("lessons")).expect("remove the lessons folder");
        put(
            &dossier,
            "decisions/DEC-001-only.md",
            entry_text("DEC-001 · Only", "decision").as_bytes(),
        );
        let (items, warnings) = all(&dossier);
        assert_eq!(items.len(), 1);
        assert!(warnings.is_empty(), "{warnings:?}");

        let missing = dossier.join("no-such-dossier");
        let (items, warnings) = all(&missing);
        assert!(items.is_empty());
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn get_finds_an_entry_in_any_case_with_or_without_a_place_prefix() {
        let (_temp, dossier) = dossier();
        let decision = put(
            &dossier,
            "decisions/DEC-001-first.md",
            entry_text("DEC-001 · First", "decision").as_bytes(),
        );
        put(
            &dossier,
            "assumptions/ASM-003-second.md",
            entry_text("ASM-003 · Second", "assumption").as_bytes(),
        );

        for id in ["DEC-001", "dec-001", "P-001:DEC-001", "p-017:dec-001"] {
            let item = get(&dossier, id).expect("the entry is found");
            assert_eq!(item.entry.id(), "DEC-001", "{id}");
            assert_eq!(item.path, decision, "{id}");
        }
        let item = get(&dossier, "P-001:asm-003").expect("the assumption is found");
        assert_eq!(item.entry.title(), "Second");
    }

    #[test]
    fn an_unknown_id_is_not_found() {
        let (_temp, dossier) = dossier();
        put(
            &dossier,
            "decisions/DEC-001-first.md",
            entry_text("DEC-001 · First", "decision").as_bytes(),
        );

        for id in ["DEC-999", "p-001:dec-999"] {
            let error = get(&dossier, id).err().expect("no entry is found");
            assert_eq!(error.code, Code::NotFound, "{id}");
            assert_eq!(error.message, "no entry DEC-999", "{id}");
        }
    }

    #[test]
    fn get_finds_an_entry_by_the_file_named_after_its_id() {
        let (_temp, dossier) = dossier();
        let named = put(
            &dossier,
            "decisions/DEC-001-first.md",
            entry_text("DEC-001 · First", "decision").as_bytes(),
        );
        put(
            &dossier,
            "decisions/DEC-002-second.md",
            entry_text("DEC-002 · Second", "decision").as_bytes(),
        );

        let item = get(&dossier, "p-017:dec-001").expect("the entry is found");
        assert_eq!(item.path, named);
        assert_eq!(item.entry.title(), "First");
    }

    #[test]
    fn get_finds_an_entry_whose_file_name_does_not_start_with_its_id() {
        let (_temp, dossier) = dossier();
        let misnamed = put(
            &dossier,
            "decisions/notes-on-the-rig.md",
            entry_text("DEC-002 · Rig notes", "decision").as_bytes(),
        );

        let item = get(&dossier, "DEC-002").expect("the entry is found");
        assert_eq!(item.path, misnamed);
        assert_eq!(item.entry.title(), "Rig notes");
    }

    #[test]
    fn get_gives_the_item_all_gives_when_two_files_have_the_same_id() {
        let (_temp, dossier) = dossier();
        put(
            &dossier,
            "decisions/DEC-004-second-copy.md",
            entry_text("DEC-004 · Second copy", "decision").as_bytes(),
        );
        put(
            &dossier,
            "decisions/DEC-004-first-copy.md",
            entry_text("DEC-004 · First copy", "decision").as_bytes(),
        );
        put(
            &dossier,
            "decisions/aaa-copy.md",
            entry_text("DEC-004 · Misnamed copy", "decision").as_bytes(),
        );

        let (items, _) = all(&dossier);
        let expected = items
            .iter()
            .find(|item| item.entry.id() == "DEC-004")
            .expect("all finds DEC-004");
        let item = get(&dossier, "DEC-004").expect("the entry is found");
        assert_eq!(item.path, expected.path);
        assert_eq!(item.raw, expected.raw);
    }

    #[test]
    fn a_second_all_returns_the_same_items() {
        let (_temp, dossier) = dossier();
        for (relative, heading) in [
            ("decisions/DEC-001-first.md", "DEC-001 · First"),
            ("decisions/DEC-002-second.md", "DEC-002 · Second"),
        ] {
            put(
                &dossier,
                relative,
                entry_text(heading, "decision").as_bytes(),
            );
        }

        let (first, first_warnings) = all(&dossier);
        let (second, second_warnings) = all(&dossier);

        assert_eq!(first_warnings, second_warnings);
        assert_eq!(first.len(), 2);
        assert_eq!(first.len(), second.len());
        for (a, b) in first.iter().zip(&second) {
            assert_eq!(a.path, b.path);
            assert_eq!(a.raw, b.raw);
            assert_eq!(a.entry.id(), b.entry.id());
        }
    }

    #[test]
    fn a_file_changed_on_disk_with_another_length_is_read_again() {
        let (_temp, dossier) = dossier();
        let path = put(
            &dossier,
            "decisions/DEC-001-first.md",
            entry_text("DEC-001 · First", "decision").as_bytes(),
        );
        let (items, _) = all(&dossier);
        assert_eq!(items[0].entry.title(), "First");

        fs::write(&path, entry_text("DEC-001 · First, but longer", "decision"))
            .expect("rewrite the file");

        let (items, warnings) = all(&dossier);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(items[0].entry.title(), "First, but longer");
    }

    #[test]
    fn a_file_written_again_with_the_same_length_is_read_again_after_forget() {
        let (_temp, dossier) = dossier();
        let path = put(
            &dossier,
            "decisions/DEC-001-first.md",
            entry_text("DEC-001 · First", "decision").as_bytes(),
        );
        let (items, _) = all(&dossier);
        assert_eq!(items[0].entry.title(), "First");

        // Same length: only the modified time could tell, and that may be the same.
        fs::write(&path, entry_text("DEC-001 · Other", "decision")).expect("rewrite the file");
        forget(&path);

        let (items, warnings) = all(&dossier);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(items[0].entry.title(), "Other");
    }

    #[test]
    fn a_removed_file_is_gone_and_a_file_that_breaks_gives_its_warning() {
        let (_temp, dossier) = dossier();
        let removed = put(
            &dossier,
            "decisions/DEC-001-first.md",
            entry_text("DEC-001 · First", "decision").as_bytes(),
        );
        let broken = put(
            &dossier,
            "decisions/DEC-002-second.md",
            entry_text("DEC-002 · Second", "decision").as_bytes(),
        );
        let (items, _) = all(&dossier);
        assert_eq!(items.len(), 2);

        fs::remove_file(&removed).expect("remove the file");
        fs::write(&broken, b"no heading in this file at all\n").expect("break the file");

        let (items, warnings) = all(&dossier);
        assert!(items.is_empty(), "{}", items.len());
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with(&broken.display().to_string()));
    }

    #[test]
    fn path_for_names_the_file_by_kind_id_and_slug_and_all_finds_it_there() {
        let (_temp, dossier) = dossier();
        assert_eq!(
            path_for(
                &dossier,
                Kind::Finding,
                "FND-007",
                "Halving the time step: no help!"
            ),
            dossier
                .join("findings")
                .join("FND-007-halving-the-time-step-no-help.md")
        );
        assert_eq!(
            path_for(&dossier, Kind::Lesson, "LES-004", "   "),
            dossier.join("lessons").join("LES-004-entry.md")
        );

        let path = path_for(&dossier, Kind::Decision, "DEC-010", "Use the rig");
        fs::write(&path, entry_text("DEC-010 · Use the rig", "decision")).expect("write entry");
        let (items, warnings) = all(&dossier);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].path, path);
    }

    /// Only the tests that trust a snapshot take this lock, since the snapshot is one slot.
    static SNAPSHOT_TESTS: Mutex<()> = Mutex::new(());

    fn ids(items: &[Item]) -> Vec<String> {
        items.iter().map(|item| item.entry.id()).collect()
    }

    fn write_entry(dossier: &Path, relative: &str, heading: &str) -> PathBuf {
        put(
            dossier,
            relative,
            entry_text(heading, "decision").as_bytes(),
        )
    }

    #[test]
    fn a_snapshot_is_patched_by_forget_and_gives_the_order_of_all() {
        let _only = SNAPSHOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (_temp, dossier) = dossier();
        write_entry(&dossier, "decisions/DEC-001-a.md", "DEC-001 · A");
        write_entry(&dossier, "decisions/DEC-003-c.md", "DEC-003 · C");
        let _trusting = trust_snapshot_of(&dossier);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001", "DEC-003"]);

        // A new file is part of it once forgotten, at its place in the order.
        let new = write_entry(&dossier, "decisions/DEC-002-b.md", "DEC-002 · B");
        forget(&new);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001", "DEC-002", "DEC-003"]);

        // A changed file is read again.
        let changed = dossier.join("decisions").join("DEC-001-a.md");
        fs::write(&changed, entry_text("DEC-001 · Changed", "decision")).expect("write");
        forget(&changed);
        let (items, _) = all(&dossier);
        assert_eq!(items[0].entry.title(), "Changed");

        // A removed file is gone.
        fs::remove_file(&new).expect("remove");
        forget(&new);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001", "DEC-003"]);
        assert_eq!(
            get(&dossier, "dec-003").expect("found").entry.id(),
            "DEC-003"
        );
        assert!(matches!(get(&dossier, "DEC-002"), Err(ref e) if e.code == Code::NotFound));
    }

    #[test]
    fn a_snapshot_does_not_read_the_folders_again_and_verify_drops_it_when_the_journal_grew() {
        let _only = SNAPSHOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (_temp, dossier) = dossier();
        fs::create_dir_all(dossier.join(".state")).expect("state folder");
        let journal = dossier.join(".state").join("journal.jsonl");
        fs::write(&journal, "one\n").expect("journal");
        write_entry(&dossier, "decisions/DEC-001-a.md", "DEC-001 · A");
        let _trusting = trust_snapshot_of(&dossier);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001"]);

        // A file that nobody told the store about is not seen: that is what the snapshot saves.
        write_entry(&dossier, "decisions/DEC-002-b.md", "DEC-002 · B");
        assert_eq!(ids(&all(&dossier).0), ["DEC-001"]);
        verify(&dossier);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001"]);

        // Another writer made a change: its journal line shows, and the snapshot is read again.
        fs::write(&journal, "one\ntwo\n").expect("journal");
        verify(&dossier);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001", "DEC-002"]);

        // After our own change and note_journal the snapshot stays.
        fs::write(&journal, "one\ntwo\nthree\n").expect("journal");
        note_journal(&dossier);
        write_entry(&dossier, "decisions/DEC-003-c.md", "DEC-003 · C");
        verify(&dossier);
        assert_eq!(ids(&all(&dossier).0), ["DEC-001", "DEC-002"]);
    }

    #[test]
    fn a_file_that_breaks_gives_up_the_snapshot_and_dropping_the_trust_ends_it() {
        let _only = SNAPSHOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (_temp, dossier) = dossier();
        let path = write_entry(&dossier, "decisions/DEC-001-a.md", "DEC-001 · A");
        {
            let _trusting = trust_snapshot_of(&dossier);
            assert!(all(&dossier).1.is_empty());
            fs::write(&path, b"not an entry").expect("write");
            forget(&path);
            let (items, warnings) = all(&dossier);
            assert!(items.is_empty());
            assert_eq!(warnings.len(), 1, "{warnings:?}");
        }
        // Without the trust every call reads the folders.
        write_entry(&dossier, "decisions/DEC-002-b.md", "DEC-002 · B");
        fs::remove_file(&path).expect("remove");
        assert_eq!(ids(&all(&dossier).0), ["DEC-002"]);
    }

    #[test]
    fn a_trust_for_one_dossier_does_not_touch_another() {
        let _only = SNAPSHOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (_first_temp, first) = dossier();
        let (_second_temp, second) = dossier();
        write_entry(&first, "decisions/DEC-001-a.md", "DEC-001 · A");
        let _trusting = trust_snapshot_of(&first);
        assert_eq!(ids(&all(&first).0), ["DEC-001"]);
        write_entry(&second, "decisions/DEC-001-x.md", "DEC-001 · X");
        assert_eq!(ids(&all(&second).0), ["DEC-001"]);
        write_entry(&second, "decisions/DEC-002-y.md", "DEC-002 · Y");
        assert_eq!(ids(&all(&second).0), ["DEC-001", "DEC-002"]);
    }

    #[test]
    fn many_files_are_read_on_several_threads_and_come_in_the_same_order_with_the_same_warnings() {
        let _only = SNAPSHOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (_temp, dossier) = dossier();
        let count = PARALLEL_FROM * 2 + 7;
        for number in 1..=count {
            let id = format!("DEC-{number:04}");
            write_entry(
                &dossier,
                &format!("decisions/{id}-d.md"),
                &format!("{id} · Decision {number}"),
            );
        }
        let broken = put(&dossier, "decisions/DEC-9000-broken.md", b"not an entry");
        let (items, warnings) = all(&dossier);
        assert_eq!(items.len(), count);
        let want: Vec<String> = (1..=count)
            .map(|number| format!("DEC-{number:04}"))
            .collect();
        assert_eq!(ids(&items), want);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with(&broken.display().to_string()));
        // Read again from the cache, the same.
        let (again, again_warnings) = all(&dossier);
        assert_eq!(ids(&again), want);
        assert_eq!(again_warnings, warnings);
    }
}
