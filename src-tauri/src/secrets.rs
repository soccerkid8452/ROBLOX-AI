// API key storage: Windows Credential Manager via `keyring` (DPAPI-backed).
// The key is never sent to React, the plugin, logs, or SQLite.
use keyring::Entry;

const SERVICE: &str = "titan-ai-studio";
const ACCOUNT: &str = "gonkarouter-api-key";

pub fn save_key(key: &str) -> Result<(), String> {
    let e = Entry::new(SERVICE, ACCOUNT).map_err(|e| e.to_string())?;
    e.set_password(key).map_err(|e| e.to_string())
}

pub fn load_key() -> Result<Option<String>, String> {
    let e = Entry::new(SERVICE, ACCOUNT).map_err(|e| e.to_string())?;
    match e.get_password() {
        Ok(k) if !k.trim().is_empty() => Ok(Some(k)),
        _ => Ok(None),
    }
}

pub fn delete_key() -> Result<(), String> {
    let e = Entry::new(SERVICE, ACCOUNT).map_err(|e| e.to_string())?;
    let _ = e.delete_credential();
    Ok(())
}

pub fn has_key() -> bool { load_key().ok().flatten().is_some() }
