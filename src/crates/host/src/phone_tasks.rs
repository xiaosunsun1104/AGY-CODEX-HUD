//! Task notes delivered by the user's own sync folder (for example iCloud Drive).
//! Only Settings selects the folder and project. A note supplies text only.
use crate::messages::AgentMessages;
use agent_hud_messaging::UserTarget;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, PoisonError,
    },
    time::{Duration, SystemTime},
};

const MAX_NOTE_BYTES: u64 = 8 * 1024;
const VISIBLE_NOTES: usize = 12;

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    directory: Option<PathBuf>,
    project: Option<String>,
    automatic: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Note {
    id: String,
    text: String,
}

pub(crate) struct PhoneTasks {
    data: PathBuf,
    selection: Mutex<Settings>,
    messages: Arc<AgentMessages>,
}

impl PhoneTasks {
    pub(crate) fn start(
        data: PathBuf,
        messages: Arc<AgentMessages>,
        stopped: Arc<AtomicBool>,
    ) -> Result<Arc<Self>, String> {
        let selection = match fs::read(data.join("settings.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| error.to_string())?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Settings::default(),
            Err(error) => return Err(error.to_string()),
        };
        let tasks = Arc::new(Self { data, selection: Mutex::new(selection), messages });
        let worker = Arc::downgrade(&tasks);
        std::thread::Builder::new()
            .name("agy-phone-tasks".into())
            .spawn(move || {
                while !stopped.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_secs(5));
                    if stopped.load(Ordering::Acquire) {
                        break;
                    }
                    let Some(tasks) = worker.upgrade() else { break };
                    if let Some((note, project)) = tasks.claim_automatic() {
                        let _ = tasks.deliver(note, &project);
                    }
                }
            })
            .map_err(|error| error.to_string())?;
        Ok(tasks)
    }

    pub(crate) fn request(&self, params: &Value) -> Result<Value, String> {
        match params["operation"].as_str() {
            Some("status") => self.status(),
            Some("save") => {
                let settings: Settings = serde_json::from_value(params["settings"].clone())
                    .map_err(|_| "Invalid phone task settings")?;
                if let Some(directory) = &settings.directory {
                    if !directory.is_absolute() || !directory.is_dir() {
                        return Err("Choose an existing absolute inbox folder.".into());
                    }
                }
                if let Some(project) = &settings.project {
                    if !self.projects()?.contains(project) {
                        return Err("Choose a project offered by Codex.".into());
                    }
                }
                if settings.automatic && (settings.directory.is_none() || settings.project.is_none()) {
                    return Err("Choose the inbox folder and Codex project first.".into());
                }
                let mut current = self.selection.lock().unwrap_or_else(PoisonError::into_inner);
                self.save(&self.data.join("settings.json"), &settings)?;
                *current = settings;
                Ok(Value::Null)
            }
            Some("compose") => {
                let text = params["text"].as_str().map(str::trim)
                    .filter(|text| !text.is_empty() && text.len() as u64 <= MAX_NOTE_BYTES)
                    .ok_or("Enter a task up to 8 KiB.")?;
                let folder = self.selection.lock().unwrap_or_else(PoisonError::into_inner)
                    .project.clone().ok_or("Choose a Codex project first.")?;
                let target = UserTarget::New { client: "codex".into(), folder };
                self.messages.as_user(|messages, host| {
                    messages.user_send(&target, text, host, chrono::Utc::now().timestamp_millis())
                })?
            }
            Some("deliver" | "dismiss") => {
                let id = params["id"].as_str().filter(|id| valid_name(id))
                    .ok_or("Invalid task filename")?;
                let dismiss = params["operation"] == "dismiss";
                let (note, project) = {
                    let current = self.selection.lock().unwrap_or_else(PoisonError::into_inner);
                    let directory = current.directory.as_ref().ok_or("The task inbox is off.")?;
                    let project = current.project.clone();
                    if !dismiss && project.is_none() {
                        return Err("Choose a Codex project first.".into());
                    }
                    let note = read_note(directory, id).ok_or("The task file could not be read.")?;
                    if !claim(&self.data, id).map_err(|error| error.to_string())? {
                        return Err("This task is already recorded.".into());
                    }
                    (note, project)
                };
                if dismiss {
                    self.record(id, &json!({"state":"dismissed"}))
                } else {
                    self.deliver(note, project.as_deref().unwrap_or_default())
                }
            }
            _ => Err("Unknown phone task request".into()),
        }
    }

    fn projects(&self) -> Result<Vec<String>, String> {
        self.messages.as_user(|messages, host| messages.phone_start_folders(host))
    }

    fn status(&self) -> Result<Value, String> {
        let (settings, notes, warning) = {
            let current = self.selection.lock().unwrap_or_else(PoisonError::into_inner);
            let (notes, warning) = match current.directory.as_deref().map(filenames).transpose() {
                Ok(notes) => (notes.unwrap_or_default(), None),
                Err(error) => (Vec::new(), Some(format!("The task inbox could not be read: {error}"))),
            };
            (serde_json::to_value(&*current).map_err(|error| error.to_string())?, notes, warning)
        };
        let notes: Vec<_> = settings["directory"].as_str().map(|directory| {
            notes.iter().rev().filter_map(|id| {
                let receipt = self.data.join("receipts").join(id);
                if receipt.is_file() {
                    let result: Value = fs::read(receipt).ok()
                        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                        .unwrap_or_else(|| json!({"state":"unknown"}));
                    Some(json!({"id": id, "result": result}))
                } else {
                    read_note(Path::new(directory), id).map(|note| json!({"id": id, "text":note.text}))
                }
            }).take(VISIBLE_NOTES).collect()
        }).unwrap_or_default();
        Ok(json!({"settings": settings, "projects": self.projects().unwrap_or_default(), "notes": notes, "warning": warning}))
    }

    fn claim_automatic(&self) -> Option<(Note, String)> {
        let current = self.selection.lock().unwrap_or_else(PoisonError::into_inner);
        if !current.automatic {
            return None;
        }
        let (directory, project) = (current.directory.as_ref()?, current.project.as_ref()?);
        for id in filenames(directory).ok()? {
            if self.data.join("receipts").join(&id).is_file() {
                continue;
            }
            let Some(note) = read_note(directory, &id) else { continue };
            if !self.projects().ok()?.contains(project) {
                return None;
            }
            if claim(&self.data, &id).ok()? {
                return Some((note, project.clone()));
            }
        }
        None
    }

    fn deliver(&self, note: Note, project: &str) -> Result<Value, String> {
        let result = self.messages.as_user(|messages, host| {
            messages.phone_start(project, &note.text, host, chrono::Utc::now().timestamp_millis())
        }).and_then(|reply| reply)
            .unwrap_or_else(|reason| json!({"state":"unknown","reason":reason}));
        self.record(&note.id, &result)
    }

    fn record(&self, id: &str, result: &Value) -> Result<Value, String> {
        self.save(&self.data.join("receipts").join(id), result)?;
        Ok(result.clone())
    }

    fn save(&self, path: &Path, value: &impl Serialize) -> Result<(), String> {
        agent_hud_runtime::delivery::atomic_json(path, value).map_err(|error| error.to_string())
    }
}

fn valid_name(name: &str) -> bool {
    name.strip_prefix("agy-").and_then(|rest| rest.strip_suffix(".txt"))
        .is_some_and(|id| {
            !id.is_empty() && id.len() <= 64
                && id.bytes().all(|ch| ch.is_ascii_digit() || ch == b'-')
                && id.as_bytes()[0].is_ascii_digit()
        })
}

fn filenames(directory: &Path) -> io::Result<Vec<String>> {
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

fn read_note(directory: &Path, id: &str) -> Option<Note> {
    read_note_at(directory, id, SystemTime::now())
}

fn read_note_at(directory: &Path, id: &str, now: SystemTime) -> Option<Note> {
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
    File::open(path).ok()?.take(MAX_NOTE_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 != meta.len() {
        return None;
    }
    let text = std::str::from_utf8(&bytes).ok()?.trim_start_matches('\u{feff}').trim();
    if text.is_empty() || text.contains('\0') {
        return None;
    }
    Some(Note { id: id.to_owned(), text: text.to_owned() })
}

// The receipt reservation is durable before starting the session. A process
// that stopped between start and acknowledgment must not replay the note.
fn claim(data: &Path, id: &str) -> io::Result<bool> {
    let receipts = data.join("receipts");
    fs::create_dir_all(&receipts)?;
    match OpenOptions::new().write(true).create_new(true).open(receipts.join(id)) {
        Ok(file) => { file.sync_all()?; Ok(true) }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_shortcut_notes_are_discovered() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["agy-20261205-112233-1222.txt", "agy-20261204.txt", "receipt.txt", "agy-shell.ps1", "agy-test.txt"] {
            fs::write(folder.path().join(name), "你好").unwrap();
        }
        fs::create_dir(folder.path().join("agy-20261206.txt")).unwrap();
        assert_eq!(filenames(folder.path()).unwrap(), ["agy-20261204.txt", "agy-20261205-112233-1222.txt"]);
        assert!(!valid_name("agy-../345.txt"));
        assert!(!valid_name("agy-5.txt:stream"));
    }

    #[test]
    fn duplicate_and_concurrent_claims_dispatch_once() {
        let folder = tempfile::tempdir().unwrap();
        let claims = std::thread::scope(|scope| {
            (0..8).map(|_| scope.spawn(|| claim(folder.path(), "agy-123.txt").unwrap()))
                .collect::<Vec<_>>().into_iter().map(|thread| thread.join().unwrap())
                .filter(|claimed| *claimed).count()
        });
        assert_eq!(claims, 1);
        assert!(!claim(folder.path(), "agy-123.txt").unwrap());
    }

    #[test]
    fn waits_for_the_sync_write_and_reads_only_bounded_utf8_text() {
        let folder = tempfile::tempdir().unwrap();
        let name = "agy-20261205-120000-100.txt";
        let file = folder.path().join(name);
        fs::write(&file, "\u{feff}  请总结 README。 \n").unwrap();
        let modified = fs::metadata(&file).unwrap().modified().unwrap();
        let later = SystemTime::now() + Duration::from_secs(10);
        assert!(read_note_at(folder.path(), name, modified).is_none());
        assert_eq!(read_note_at(folder.path(), name, later).unwrap().text, "请总结 README。");
        fs::write(&file, vec![b'a'; MAX_NOTE_BYTES as usize + 1]).unwrap();
        assert!(read_note_at(folder.path(), name, later).is_none());
        fs::write(&file, [0xff, 0xff]).unwrap();
        assert!(read_note_at(folder.path(), name, later).is_none());
    }
}
