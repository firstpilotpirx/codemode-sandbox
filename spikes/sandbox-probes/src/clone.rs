//! A copy-on-write copy of a folder without the excluded names. Every file is
//! cloned on its own, never a whole folder.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::{fs, io, thread};

use anyhow::{Context, Result, anyhow};

/// From `sys/clonefile.h`; the `libc` crate does not name it.
const CLONE_NOFOLLOW: u32 = 1;

type Pair = (PathBuf, PathBuf);

/// Copy `source` into the existing folder `target`; returns the number of
/// cloned files. `workers` threads clone side by side.
pub fn copy(source: &Path, target: &Path, excluded: &[&str], workers: usize) -> Result<usize> {
    let mut files = Vec::new();
    let mut folders = vec![(source.to_owned(), target.to_owned())];
    while let Some((from, to)) = folders.pop() {
        for entry in fs::read_dir(&from)? {
            let entry = entry?;
            let name = entry.file_name();
            if excluded
                .iter()
                .any(|hidden| name.eq_ignore_ascii_case(hidden))
            {
                continue;
            }
            let (from, to) = (entry.path(), to.join(&name));
            let kind = entry.file_type()?;
            if kind.is_dir() {
                fs::create_dir(&to)?;
                folders.push((from, to));
            } else if kind.is_symlink() {
                symlink(fs::read_link(&from)?, &to)?;
            } else if kind.is_file() {
                if workers == 1 {
                    clone_file(&from, &to)?;
                }
                files.push((from, to));
            }
        }
    }
    if workers > 1 {
        clone_side_by_side(&files, workers)?;
    }
    Ok(files.len())
}

fn clone_side_by_side(files: &[Pair], workers: usize) -> Result<()> {
    let share = files.len().div_ceil(workers).max(1);
    thread::scope(|scope| {
        let threads: Vec<_> = files
            .chunks(share)
            .map(|chunk| {
                scope.spawn(|| chunk.iter().try_for_each(|(from, to)| clone_file(from, to)))
            })
            .collect();
        for thread in threads {
            thread.join().map_err(|_| anyhow!("a thread died"))??;
        }
        Ok(())
    })
}

fn clone_file(from: &Path, to: &Path) -> Result<()> {
    let source = CString::new(from.as_os_str().as_bytes())?;
    let target = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both pointers come from live `CString`s, so they are valid and
    // end with a zero byte; `clonefile` keeps neither.
    let status = unsafe { libc::clonefile(source.as_ptr(), target.as_ptr(), CLONE_NOFOLLOW) };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error()).with_context(|| format!("clone {}", from.display()))
    }
}
