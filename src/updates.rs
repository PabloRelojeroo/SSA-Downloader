use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

pub fn state_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("SSA-Downloader").join("versions.json")
}

pub fn load() -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(txt) = std::fs::read_to_string(state_path()) else { return out };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else { return out };
    if let Some(o) = v.as_object() {
        for (k, val) in o {
            if let Some(s) = val.as_str() {
                out.insert(k.clone(), s.to_string());
            }
        }
    }
    out
}

pub fn save(m: &HashMap<String, String>) {
    let p = state_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let obj: serde_json::Map<String, serde_json::Value> = m
        .iter()
        .map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone())))
        .collect();
    let _ = std::fs::write(p, serde_json::Value::Object(obj).to_string());
}

pub fn latest_tag(repo: &str) -> Option<String> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(25))
        .user_agent(crate::net::UA)
        .build();
    let url = format!("https://github.com/{repo}/releases/latest");
    let resp = match agent.get(&url).call() {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(_) => return None,
    };
    let loc = resp.header("location")?.to_string();
    if !loc.contains("/tag/") {
        return None;
    }
    let tag = loc.rsplit("/tag/").next()?;
    let tag = tag.split(['?', '#']).next()?.trim();
    (!tag.is_empty()).then(|| tag.to_string())
}

pub fn latest_commit(repo: &str) -> Option<String> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(25))
        .user_agent(crate::net::UA)
        .build();
    let url = format!("https://api.github.com/repos/{repo}/commits?per_page=1");
    let value = agent.get(&url).call().ok()?.into_json::<serde_json::Value>().ok()?;
    let sha = value.get(0)?.get("sha")?.as_str()?;
    let end = sha.len().min(12);
    Some(sha[..end].to_string())
}

pub fn spawn_check(items: Vec<(String, String, bool)>) -> mpsc::Receiver<(String, Option<String>)> {
    let (tx, rx) = mpsc::channel();
    let queue = Arc::new(Mutex::new(items));
    for _ in 0..4 {
        let q = queue.clone();
        let tx = tx.clone();
        std::thread::spawn(move || loop {
            let next = q.lock().unwrap().pop();
            let Some((key, repo, raw)) = next else { break };
            let tag = if raw { latest_commit(&repo) } else { latest_tag(&repo) };
            if tx.send((key, tag)).is_err() {
                break;
            }
        });
    }
    rx
}
