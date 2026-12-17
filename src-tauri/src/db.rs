// SQLite: metadata, history, settings, tasks, system map, usage, routing.
use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Db { conn: Mutex<Connection> }

impl Db {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        if let Some(p) = path.parent() { let _ = std::fs::create_dir_all(p); }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }
    fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(r#"
        CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS tasks (id TEXT PRIMARY KEY, title TEXT, agent TEXT, state TEXT, detail TEXT, created_at TEXT, updated_at TEXT);
        CREATE TABLE IF NOT EXISTS history (id TEXT PRIMARY KEY, ts TEXT, kind TEXT, summary TEXT, detail TEXT);
        CREATE TABLE IF NOT EXISTS system_map (id TEXT PRIMARY KEY, ts TEXT, project_name TEXT, nodes_json TEXT, edges_json TEXT);
        CREATE TABLE IF NOT EXISTS usage (id TEXT PRIMARY KEY, ts TEXT, model TEXT, requested_model TEXT, prompt_tokens INTEGER, completion_tokens INTEGER, total_tokens INTEGER, cost_usd REAL, fallback INTEGER, task_kind TEXT);
        CREATE TABLE IF NOT EXISTS routing (id TEXT PRIMARY KEY, ts TEXT, task_kind TEXT, requested_model TEXT, actual_model TEXT, fallback INTEGER, reason TEXT);
        CREATE TABLE IF NOT EXISTS ops_log (id TEXT PRIMARY KEY, ts TEXT, batch_id TEXT, op_json TEXT, status TEXT);
        CREATE TABLE IF NOT EXISTS backups (id TEXT PRIMARY KEY, ts TEXT, path TEXT, kind TEXT);
        "#).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn set_setting(&self, k: &str, v: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![k, v]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn get_setting(&self, k: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut st = conn.prepare("SELECT value FROM settings WHERE key=?1").map_err(|e| e.to_string())?;
        let r = st.query_row(params![k], |r| r.get::<_, String>(0));
        match r { Ok(v) => Ok(Some(v)), Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None), Err(e) => Err(e.to_string()) }
    }
    pub fn log_history(&self, kind: &str, summary: &str, detail: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let id = uuid::Uuid::new_v4().to_string();
        let ts = chrono::Utc::now().to_rfc3339();
        conn.execute("INSERT INTO history(id,ts,kind,summary,detail) VALUES(?1,?2,?3,?4,?5)", params![id, ts, kind, summary, detail]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn recent_history(&self, limit: i64) -> Result<Vec<(String, String, String, String)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut st = conn.prepare("SELECT ts,kind,summary,detail FROM history ORDER BY ts DESC LIMIT ?1").map_err(|e| e.to_string())?;
        let rows = st.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows { out.push(r.map_err(|e| e.to_string())?); }
        Ok(out)
    }
    pub fn record_usage(&self, u: &crate::models::UsageRecord) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("INSERT INTO usage(id,ts,model,requested_model,prompt_tokens,completion_tokens,total_tokens,cost_usd,fallback,task_kind) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![u.id, u.ts, u.model, u.requested_model, u.prompt_tokens, u.completion_tokens, u.total_tokens, u.cost_usd, if u.fallback {1} else {0}, u.task_kind]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn record_route(&self, r: &crate::models::RouteRecord) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("INSERT INTO routing(id,ts,task_kind,requested_model,actual_model,fallback,reason) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![r.id, r.ts, r.task_kind, r.requested_model, r.actual_model, if r.fallback {1} else {0}, r.reason]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn usage_totals(&self) -> Result<(u64, u64, f64, i64), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut st = conn.prepare("SELECT COALESCE(SUM(prompt_tokens),0), COALESCE(SUM(completion_tokens),0), COALESCE(SUM(cost_usd),0), COUNT(*) FROM usage").map_err(|e| e.to_string())?;
        let r = st.query_row([], |r| Ok((r.get::<_, u64>(0)?, r.get::<_, u64>(1)?, r.get::<_, f64>(2)?, r.get::<_, i64>(3)?))).map_err(|e| e.to_string())?;
        Ok(r)
    }
    pub fn save_system_map(&self, project: &str, nodes: &str, edges: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let id = uuid::Uuid::new_v4().to_string();
        let ts = chrono::Utc::now().to_rfc3339();
        conn.execute("INSERT INTO system_map(id,ts,project_name,nodes_json,edges_json) VALUES(?1,?2,?3,?4,?5)", params![id, ts, project, nodes, edges]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn latest_system_map(&self) -> Result<Option<(String, String, String, String)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut st = conn.prepare("SELECT ts,project_name,nodes_json,edges_json FROM system_map ORDER BY ts DESC LIMIT 1").map_err(|e| e.to_string())?;
        match st.query_row([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))) {
            Ok(v) => Ok(Some(v)), Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None), Err(e) => Err(e.to_string()),
        }
    }
    pub fn log_op(&self, batch: &str, op_json: &str, status: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let id = uuid::Uuid::new_v4().to_string();
        let ts = chrono::Utc::now().to_rfc3339();
        conn.execute("INSERT INTO ops_log(id,ts,batch_id,op_json,status) VALUES(?1,?2,?3,?4,?5)", params![id, ts, batch, op_json, status]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn upsert_task(&self, id: &str, title: &str, agent: &str, state: &str, detail: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let ts = chrono::Utc::now().to_rfc3339();
        conn.execute("INSERT INTO tasks(id,title,agent,state,detail,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?6) ON CONFLICT(id) DO UPDATE SET state=excluded.state, detail=excluded.detail, updated_at=excluded.updated_at",
            params![id, title, agent, state, detail, ts]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn list_tasks(&self) -> Result<Vec<(String, String, String, String, String)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut st = conn.prepare("SELECT id,title,agent,state,detail FROM tasks ORDER BY updated_at DESC").map_err(|e| e.to_string())?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows { out.push(r.map_err(|e| e.to_string())?); }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_roundtrip() {
        let dir = std::env::temp_dir().join(format!("titan-test-{}.db", uuid::Uuid::new_v4()));
        let db = Db::open(dir.clone()).unwrap();
        db.set_setting("k", "v").unwrap();
        assert_eq!(db.get_setting("k").unwrap().as_deref(), Some("v"));
        let _ = std::fs::remove_file(dir);
    }
}
