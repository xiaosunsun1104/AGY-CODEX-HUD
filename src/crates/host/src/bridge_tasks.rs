//! Read only task metadata from the two public MCP bridge formats.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};
use uuid::Uuid;

const MAX_RECORDS: usize = 12;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Job {
    id: Uuid,
    kind: String,
    status: String,
    phase: Option<String>,
    elapsed_ms: Option<u64>,
    test_status: Option<String>,
    patch_ready: Option<bool>,
    stale: bool,
    finished_ms: Option<i64>,
}

#[derive(Serialize)]
struct Source {
    state: &'static str,
    jobs: Vec<Job>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BridgeTasks {
    codex: Source,
    antigravity: Source,
    connect_codex: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodexStatus {
    schema_version: u32,
    job_id: Uuid,
    kind: String,
    status: String,
    phase: String,
    updated_at: DateTime<Utc>,
    elapsed_ms: u64,
    test_status: String,
    patch_ready: bool,
}

#[derive(Deserialize)]
struct AntigravitySnapshot {
    version: u32,
    record: AntigravityTask,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AntigravityTask {
    task_id: Uuid,
    status: String,
    mode: Option<String>,
    created_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
}

fn absolute_config(value: Option<&str>) -> Option<PathBuf> {
    value
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn codex_config(home: &Path) -> PathBuf {
    home.join(".gemini/config/plugins/codex-mcp-for-agy/mcp_config.json")
}

fn default_codex_status(home: &Path) -> PathBuf {
    home.join(".agy-codex-hud/codex-jobs")
}

fn installed_codex_status(home: &Path) -> Option<PathBuf> {
    let config = fs::read_to_string(codex_config(home)).ok()?;
    let value = serde_json::from_str::<serde_json::Value>(&config).ok()?;
    absolute_config(
        value
            .pointer("/mcpServers/codex/env/CODEX_MCP_STATUS_DIR")
            .and_then(serde_json::Value::as_str),
    )
}

fn codex_job(file_id: Uuid, status: CodexStatus, now: DateTime<Utc>) -> Option<Job> {
    if status.schema_version != 1
        || status.job_id != file_id
        || !matches!(status.kind.as_str(), "review" | "implementation")
        || !matches!(
            status.status.as_str(),
            "running" | "cancelling" | "completed" | "failed" | "cancelled" | "timed_out"
        )
        || !matches!(
            status.phase.as_str(),
            "preparing_checkout" | "running_codex" | "collecting_patch" | "finished"
        )
        || !matches!(
            status.test_status.as_str(),
            "not_requested" | "pending" | "passed" | "failed" | "unverified"
        )
    {
        return None;
    }
    let stale = matches!(status.status.as_str(), "running" | "cancelling")
        && (now - status.updated_at).num_seconds() > 45;
    Some(Job {
        finished_ms: Some(status.updated_at.timestamp_millis()),
        id: file_id,
        kind: status.kind,
        status: status.status,
        phase: Some(status.phase),
        elapsed_ms: Some(status.elapsed_ms),
        test_status: Some(status.test_status),
        patch_ready: Some(status.patch_ready),
        stale,
    })
}

fn antigravity_job(
    file_id: Uuid,
    snapshot: AntigravitySnapshot,
    now: DateTime<Utc>,
    modified: SystemTime,
) -> Option<Job> {
    let task = snapshot.record;
    if snapshot.version != 1
        || task.task_id != file_id
        || !matches!(
            task.status.as_str(),
            "queued"
                | "starting"
                | "running"
                | "streaming"
                | "completed"
                | "failed"
                | "cancelled"
                | "timeout"
        )
    {
        return None;
    }
    let stale = matches!(
        task.status.as_str(),
        "queued" | "starting" | "running" | "streaming"
    ) && (now - DateTime::<Utc>::from(modified)).num_minutes() >= 5;
    let duration = (task.completed_at.unwrap_or(now) - task.created_at).num_milliseconds();
    let kind = match task.mode.as_deref() {
        Some("write") => "implementation",
        Some("read-only") => "review",
        _ => "task",
    };
    Some(Job {
        finished_ms: task.completed_at.map(|at| at.timestamp_millis()),
        id: file_id,
        kind: kind.into(),
        status: task.status,
        phase: None,
        elapsed_ms: u64::try_from(duration).ok(),
        test_status: None,
        patch_ready: None,
        stale,
    })
}

fn source(
    directory: &Path,
    prefix: &str,
    max_bytes: u64,
    parse: impl Fn(Uuid, &[u8], SystemTime) -> Option<Job>,
) -> Source {
    let read = match fs::read_dir(directory) {
        Ok(read) => read,
        Err(error) => {
            return Source {
                state: if error.kind() == std::io::ErrorKind::NotFound {
                    "waiting"
                } else {
                    "unavailable"
                },
                jobs: Vec::new(),
            };
        }
    };
    let mut paths: Vec<_> = read
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let id = Uuid::parse_str(name.to_str()?.strip_prefix(prefix)?.strip_suffix(".json")?)
                .ok()?;
            let metadata = fs::symlink_metadata(entry.path()).ok()?;
            (metadata.is_file() && metadata.len() <= max_bytes).then_some((
                metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                id,
                entry.path(),
            ))
        })
        .collect();
    paths.sort_unstable_by_key(|a| std::cmp::Reverse(a.0));
    let jobs = paths
        .into_iter()
        .take(MAX_RECORDS * 2)
        .filter_map(|(modified, id, path)| {
            let file = fs::File::open(path).ok()?;
            let mut bytes = Vec::new();
            file.take(max_bytes + 1).read_to_end(&mut bytes).ok()?;
            if bytes.len() as u64 > max_bytes {
                return None;
            }
            parse(id, &bytes, modified)
        })
        .take(MAX_RECORDS)
        .collect();
    Source {
        state: "ready",
        jobs,
    }
}

fn collect(home: &Path, now: DateTime<Utc>) -> BridgeTasks {
    let configured = installed_codex_status(home).or_else(|| absolute_env("CODEX_MCP_STATUS_DIR"));
    let connect_codex = configured.is_none() && codex_config(home).is_file();
    let codex = source(
        &configured.unwrap_or_else(|| default_codex_status(home)),
        "codex-job-",
        8192,
        |id, bytes, _| codex_job(id, serde_json::from_slice(bytes).ok()?, now),
    );
    let antigravity = source(
        &absolute_env("BRIDGE_STATE_DIRECTORY").unwrap_or_else(|| home.join(".agy-mcp-for-codex")),
        "",
        4 * 1024 * 1024,
        |id, bytes, modified| {
            antigravity_job(id, serde_json::from_slice(bytes).ok()?, now, modified)
        },
    );
    BridgeTasks {
        codex,
        antigravity,
        connect_codex,
    }
}

fn connect(home: &Path) -> Result<(), String> {
    if installed_codex_status(home).is_some() || absolute_env("CODEX_MCP_STATUS_DIR").is_some() {
        return Ok(());
    }
    let config = codex_config(home);
    let metadata = fs::symlink_metadata(&config)
        .map_err(|_| "Install CODEX-MCP-FOR-AGY v0.3.0 first.".to_string())?;
    if !metadata.is_file() || metadata.len() > 64 * 1024 {
        return Err("The installed MCP configuration is not a regular plugin file.".into());
    }
    let path = default_codex_status(home);
    let original = fs::read(&config).map_err(|e| e.to_string())?;
    let mut json: serde_json::Value =
        serde_json::from_slice(&original).map_err(|e| e.to_string())?;
    let server = json
        .pointer_mut("/mcpServers/codex")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or("The installed plugin does not define a Codex MCP server.")?;
    let env = server.entry("env").or_insert_with(|| serde_json::json!({}));
    let vars = env
        .as_object_mut()
        .ok_or("The plugin's environment settings are invalid.")?;
    if vars.contains_key("CODEX_MCP_STATUS_DIR") {
        return Err(
            "The plugin already has a status directory setting. Check that it is absolute.".into(),
        );
    }
    vars.insert("CODEX_MCP_STATUS_DIR".into(), serde_json::json!(path));
    let data = serde_json::to_vec_pretty(&json).map_err(|e| e.to_string())?;
    fs::create_dir_all(path).map_err(|e| e.to_string())?;
    let temp = config.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        file.write_all(&data)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        if fs::read(&config)? != original {
            return Err(std::io::Error::other(
                "The plugin settings changed. Retry after saving them.",
            ));
        }
        fs::rename(&temp, &config)
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(error.to_string());
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn bridge_tasks() -> Result<BridgeTasks, String> {
    let home = agent_hud_runtime::home_directory()?;
    tauri::async_runtime::spawn_blocking(move || collect(&home, Utc::now()))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) async fn bridge_enable_codex() -> Result<(), String> {
    let home = agent_hud_runtime::home_directory()?;
    tauri::async_runtime::spawn_blocking(move || connect(&home))
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlists_status_and_rejects_the_wrong_identity() {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let fixture = serde_json::json!({
            "schemaVersion": 1, "jobId":id, "kind":"implementation", "status":"running",
            "phase":"running_codex", "updatedAt":now - chrono::Duration::seconds(46),
            "elapsedMs":10, "testStatus":"pending", "patchReady":false,
            "prompt":"private"
        });
        let status = serde_json::from_value(fixture.clone()).unwrap();
        let parsed = serde_json::to_value(codex_job(id, status, now).unwrap()).unwrap();
        assert_eq!(parsed["stale"], true);
        assert!(parsed.get("prompt").is_none());
        assert!(codex_job(
            Uuid::new_v4(),
            serde_json::from_value(fixture).unwrap(),
            now
        )
        .is_none());
    }

    #[test]
    fn legacy_result_only_exposes_task_metadata() {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let fixture = serde_json::json!({
            "version":1, "record":{
                "taskId":id, "status":"completed", "mode":"read-only",
                "createdAt":now - chrono::Duration::seconds(24), "completedAt":now,
                "result":"private", "workingDirectory":"private"
            }
        });
        let parsed = serde_json::to_value(
            antigravity_job(
                id,
                serde_json::from_value(fixture).unwrap(),
                now,
                SystemTime::now(),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(parsed["kind"], "review");
        assert_eq!(parsed["elapsedMs"], 24000);
        assert!(parsed.get("result").is_none());
        assert!(parsed["patchReady"].is_null());
    }
}
