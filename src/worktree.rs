//! Linked git worktrees: a worktree made with `git worktree add` has no dossier of its own. The
//! commands there work on the DOSSIER folder of the main checkout, as `todo` works on its
//! `TODO.md`, so that IDs, the write lock and the journal are in one place (issue #4, D72).

use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

/// A linked worktree and the main checkout whose dossier it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redirect {
    /// The top folder of the linked worktree.
    pub worktree: PathBuf,
    /// The top folder of the main checkout.
    pub main: PathBuf,
}

/// The redirect of this program run, set once the dossier of a worktree was found.
static ACTIVE: Mutex<Option<Redirect>> = Mutex::new(None);

/// The redirect in force, None when the dossier is not that of a main checkout reached from a
/// linked worktree.
pub fn active() -> Option<Redirect> {
    ACTIVE.lock().ok().and_then(|active| active.clone())
}

/// Puts `redirect` in force: paths typed in the worktree then count as paths of the main checkout.
pub fn activate(redirect: Redirect) {
    if let Ok(mut active) = ACTIVE.lock() {
        *active = Some(redirect);
    }
}

/// If `dossier` (a DOSSIER folder that was found by walking up) lies in a linked git worktree and
/// the main checkout has a folder at the same place that `is_dossier` accepts: that folder and the
/// redirect. Otherwise None: a normal clone, a submodule, a worktree whose main checkout holds no
/// dossier, or anything that cannot be read.
pub fn redirect(dossier: &Path, is_dossier: impl Fn(&Path) -> bool) -> Option<(PathBuf, Redirect)> {
    let worktree = dossier
        .ancestors()
        .skip(1)
        .find(|folder| folder.join(".git").exists())?;
    let main = main_checkout(worktree)?;
    let relative = dossier.strip_prefix(worktree).ok()?;
    let candidate = main.join(relative);
    if candidate == dossier || !is_dossier(&candidate) {
        return None;
    }
    let redirect = Redirect {
        worktree: worktree.to_path_buf(),
        main,
    };
    Some((candidate, redirect))
}

/// The top folder of the main checkout when `folder` is the top folder of a linked worktree: its
/// `.git` is a file `gitdir: <repo>/.git/worktrees/<name>`, and that folder names the common git
/// folder in `commondir`. A submodule has no `commondir`, a clone has a `.git` folder: None.
pub fn main_checkout(folder: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(folder.join(".git")).ok()?;
    let gitdir = text.lines().find_map(|line| line.strip_prefix("gitdir:"))?;
    let gitdir = folder.join(gitdir.trim());
    let common = std::fs::read_to_string(gitdir.join("commondir")).ok()?;
    let common = clean(&gitdir.join(common.trim()));
    if common.file_name()? != ".git" {
        return None;
    }
    common.parent().map(Path::to_path_buf)
}

/// `path` with `.` and `..` resolved by its text alone, so that Windows paths stay as given (no
/// `\\?\` form).
fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A main checkout `main` with a linked worktree `tree`, made by hand as git makes them.
    /// `relative` writes the gitdir as a relative path.
    fn linked(base: &Path, relative: bool) -> (PathBuf, PathBuf) {
        let main = base.join("main");
        let tree = base.join("tree");
        let admin = main.join(".git").join("worktrees").join("tree");
        fs::create_dir_all(&admin).expect("admin folder");
        fs::create_dir_all(&tree).expect("worktree folder");
        fs::write(admin.join("commondir"), "../..\n").expect("commondir");
        let gitdir = if relative {
            "../main/.git/worktrees/tree".to_string()
        } else {
            admin.to_string_lossy().replace('\\', "/")
        };
        fs::write(tree.join(".git"), format!("gitdir: {gitdir}\n")).expect("git file");
        (main, tree)
    }

    fn dossier_in(folder: &Path) -> PathBuf {
        let dossier = folder.join("DOSSIER");
        fs::create_dir_all(&dossier).expect("dossier folder");
        dossier
    }

    #[test]
    fn a_linked_worktree_finds_its_main_checkout() {
        let dir = tempfile::tempdir().expect("temp folder");
        let (main, tree) = linked(dir.path(), false);
        assert_eq!(main_checkout(&tree), Some(main));
    }

    #[test]
    fn a_relative_gitdir_is_read_from_the_worktree_folder() {
        let dir = tempfile::tempdir().expect("temp folder");
        let (main, tree) = linked(dir.path(), true);
        assert_eq!(main_checkout(&tree), Some(main));
    }

    #[test]
    fn a_clone_a_submodule_and_a_plain_folder_have_no_main_checkout() {
        let dir = tempfile::tempdir().expect("temp folder");
        let clone = dir.path().join("clone");
        fs::create_dir_all(clone.join(".git")).expect("git folder");
        assert_eq!(main_checkout(&clone), None);

        let module = dir.path().join("module");
        let admin = dir.path().join("clone/.git/modules/module");
        fs::create_dir_all(&admin).expect("module folder");
        fs::create_dir_all(&module).expect("module checkout");
        fs::write(
            module.join(".git"),
            format!("gitdir: {}\n", admin.display()),
        )
        .expect("file");
        assert_eq!(main_checkout(&module), None);

        assert_eq!(main_checkout(dir.path()), None);
    }

    #[test]
    fn the_dossier_of_a_worktree_is_redirected_to_the_one_of_the_main_checkout() {
        let dir = tempfile::tempdir().expect("temp folder");
        let (main, tree) = linked(dir.path(), false);
        let found = dossier_in(&tree);
        let wanted = dossier_in(&main);
        let (dossier, redirect) = redirect(&found, |folder| folder.is_dir()).expect("redirected");
        assert_eq!(dossier, wanted);
        assert_eq!(
            redirect,
            Redirect {
                worktree: tree,
                main
            }
        );
    }

    #[test]
    fn a_dossier_in_a_subfolder_of_the_worktree_is_found_at_the_same_place() {
        let dir = tempfile::tempdir().expect("temp folder");
        let (main, tree) = linked(dir.path(), false);
        let found = dossier_in(&tree.join("part"));
        let wanted = dossier_in(&main.join("part"));
        let (dossier, _) = redirect(&found, |folder| folder.is_dir()).expect("redirected");
        assert_eq!(dossier, wanted);
    }

    #[test]
    fn a_main_checkout_without_a_dossier_leaves_the_worktree_on_its_own() {
        let dir = tempfile::tempdir().expect("temp folder");
        let (_, tree) = linked(dir.path(), false);
        let found = dossier_in(&tree);
        assert_eq!(redirect(&found, |folder| folder.is_dir()), None);
    }

    #[test]
    fn the_dossier_of_a_main_checkout_is_not_redirected() {
        let dir = tempfile::tempdir().expect("temp folder");
        let (main, _) = linked(dir.path(), false);
        fs::create_dir_all(main.join(".git")).expect("git folder");
        let found = dossier_in(&main);
        assert_eq!(redirect(&found, |folder| folder.is_dir()), None);
    }

    #[test]
    fn clean_resolves_dots_without_touching_the_disk() {
        assert_eq!(clean(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
    }
}
