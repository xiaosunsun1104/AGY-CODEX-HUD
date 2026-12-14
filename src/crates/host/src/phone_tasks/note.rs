//! Read synced task notes and reserve a receipt before dispatch.
use serde::Serialize;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::Path,
    time::{Duration, SystemTime},
};

pub(super) const MAX_NOTE_BYTES: u64 = 8 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Note {
    pub(super) id: String,
    pub(super) text: String,
}

pub(super) fn valid_name(name: &str) -> bool {
    name.strip_prefix("agy-")
        .and_then(|rest| rest.strip_suffix(".txt"))
        .is_some_and(|id| {
            !id.is_empty()
                && id.len() <= 64
                && id.bytes().all(|ch| ch.is_ascii_digit() || ch == b'-')
                && id.as_bytes()[0].is_ascii_digit()
        })
}

pub(super) fn filenames(directory: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            if let Ok(name) = entry.file_name().into_string() {
                if valid_name(&name) {
                    files.push(name);
                }
            }
        }
    }
    files.sort_unstable();
    Ok(files)
}

pub(super) fn read_note(directory: &Path, id: &str) -> Option<Note> {
    read_note_at(directory, id, SystemTime::now())
}

pub(super) fn read_note_at(directory: &Path, id: &str, now: SystemTime) -> Option<Note> {
    if !valid_name(id) {
        return None;
    }
    let path = directory.join(id);
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_NOTE_BYTES {
        return None;
    }
    // Let the sync client finish writing the file before treating it as a task.
    if now.duration_since(meta.modified().ok()?).ok()? < Duration::from_secs(2) {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(MAX_NOTE_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 != meta.len() {
        return None;
    }
    let text = std::str::from_utf8(&bytes)
        .ok()?
        .trim_start_matches('\u{feff}')
        .trim();
    if text.is_empty() || text.contains('\0') {
        return None;
    }
    Some(Note {
        id: id.to_owned(),
        text: text.to_owned(),
    })
}

// The receipt reservation is durable before starting the session. A process
// that stopped between start and acknowledgment must not replay the note.
pub(super) fn claim(data: &Path, id: &str) -> io::Result<bool> {
    let receipts = data.join("receipts");
    fs::create_dir_all(&receipts)?;
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(receipts.join(id))
    {
        Ok(file) => {
            file.sync_all()?;
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}
