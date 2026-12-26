//! Persistent state management backed by mqlite.
//!
//! All fleet state (hosts, environments, VMs) is stored in a single
//! mqlite database directory. Data survives controller restarts.

use ruc::*;
use ttcore::api::FleetStatus;
use ttcore::model::*;
use ttcore::state::{Param, Param::Text, Session, Sql, Store, Tx, int, text};

/// Current schema version. Bump this when schema changes.
const SCHEMA_VERSION: u32 = 5;

/// Fleet database — the single source of truth for the controller.
pub struct Db {
    conn: Session,
}

impl Db {
    /// Open or create the database at the given path.
    ///
    /// Performs automatic schema migration if the existing database
    /// has an older version.
    pub fn open(path: &str) -> Result<Self> {
        let conn = Store::open(path)?.session()?;
        Self::migrate(&conn)?;
        Ok(Self { conn })
    }

    /// Run schema migrations from the current version to SCHEMA_VERSION.
    fn migrate(conn: &Session) -> Result<()> {
        // Create the meta table if it doesn't exist
        if conn.table_missing("_meta")? {
            conn.exec(
                "CREATE TABLE _meta (
                     key   TEXT PRIMARY KEY,
                     value TEXT NOT NULL
                 )",
                &[],
            )
            .c(d!("create meta table"))?;
        }

        let current = Self::get_schema_version(conn)?;

        if current > SCHEMA_VERSION {
            return Err(eg!(
                "database schema v{} is newer than this binary (v{}); upgrade TTstack first",
                current,
                SCHEMA_VERSION
            ));
        }

        if current < 1 {
            Self::migrate_v1(conn)?;
        }

        // v3 adds pending resource updates and conservative disk reservations.
        // v2 adds lifecycle fields in serialized records, decoded with serde defaults.
        // The version guard prevents older binaries from opening this state.

        if current < 5 {
            // Persist initial backup revisions once rather than regenerating on reads.
            conn.tx(|tx| {
                let rows = tx.query("SELECT id,data FROM vms", &[])?;
                for row in rows {
                    let id = text(&row, 0)?;
                    let mut data: serde_json::Value =
                        serde_json::from_str(&text(&row, 1)?).c(d!("VM backup migration"))?;
                    let object = data
                        .as_object_mut()
                        .ok_or_else(|| eg!("invalid VM record during backup migration"))?;
                    object
                        .entry("backup")
                        .or_insert(serde_json::to_value(ttcore::backup::State::default()).c(d!())?);
                    tx.exec(
                        "UPDATE vms SET data=$1 WHERE id=$2",
                        &[Text(&data.to_string()), Text(&id)],
                    )?;
                }
                Self::set_schema_version(tx, SCHEMA_VERSION)
            })
            .c(d!("commit backup migration"))?;
        } else {
            Self::set_schema_version(&mut conn.auto(), SCHEMA_VERSION)?;
        }

        if current < SCHEMA_VERSION {
            eprintln!("database migrated: v{current} → v{SCHEMA_VERSION}");
        }

        Ok(())
    }

    fn migrate_v1(conn: &Session) -> Result<()> {
        // v0 → v1: initial schema
        conn.tx(|tx| {
            for ddl in [
                "CREATE TABLE hosts (
                     id   TEXT PRIMARY KEY,
                     data TEXT NOT NULL
                 )",
                "CREATE TABLE envs (
                     id   TEXT PRIMARY KEY,
                     data TEXT NOT NULL
                 )",
                "CREATE TABLE vms (
                     id      TEXT PRIMARY KEY,
                     env_id  TEXT NOT NULL,
                     host_id TEXT NOT NULL,
                     data    TEXT NOT NULL
                 )",
                "CREATE INDEX idx_vms_env  ON vms(env_id)",
                "CREATE INDEX idx_vms_host ON vms(host_id)",
            ] {
                tx.exec(ddl, &[])?;
            }
            Self::set_schema_version(tx, 1)
        })
        .c(d!("migration v1"))
    }

    fn get_schema_version(conn: &Session) -> Result<u32> {
        match conn.first("SELECT value FROM _meta WHERE key = 'schema_version'", &[])? {
            Some(row) => {
                let val = text(&row, 0)?;
                val.parse::<u32>()
                    .map_err(|_| eg!(format!("invalid schema_version: {val}")))
            }
            None => Ok(0), // fresh database
        }
    }

    fn set_schema_version(sql: &mut dyn Sql, ver: u32) -> Result<()> {
        sql.upsert(
            "_meta",
            &[("key", Text("schema_version"))],
            &[("value", Text(&ver.to_string()))],
        )
        .c(d!("set schema version"))
    }

    // ── Hosts ───────────────────────────────────────────────────────

    /// Publish backup state and its host reservation delta in one durable commit.
    pub fn put_backup_observation(&self, vm: &Vm, previous_disk: u32) -> Result<()> {
        self.conn
            .tx(|tx| {
                put_vm(tx, vm)?;
                if let Some(mut host) = get_host(tx, &vm.host_id)? {
                    host.resource.disk_used = host
                        .resource
                        .disk_used
                        .saturating_sub(previous_disk)
                        .saturating_add(vm.reserved_disk());
                    put_host(tx, &host)?;
                }
                Ok(())
            })
            .c(d!("backup observation transaction"))
    }

    pub fn put_host(&self, host: &Host) -> Result<()> {
        put_host(&mut self.conn.auto(), host)
    }

    pub fn get_host(&self, id: &str) -> Result<Option<Host>> {
        get_host(&mut self.conn.auto(), id)
    }

    pub fn remove_host(&self, id: &str) -> Result<()> {
        remove_host(&mut self.conn.auto(), id)
    }

    pub fn list_hosts(&self) -> Result<Vec<Host>> {
        query_all(&mut self.conn.auto(), "SELECT data FROM hosts", &[])
    }

    pub fn host_count(&self) -> Result<usize> {
        count(&self.conn, "hosts")
    }

    // ── Environments ────────────────────────────────────────────────

    pub fn put_env(&self, env: &Env) -> Result<()> {
        put_env(&mut self.conn.auto(), env)
    }

    /// Save the complete creation plan atomically before contacting any agent.
    pub fn put_environment(&self, env: &Env, vms: &[Vm]) -> Result<()> {
        self.conn
            .tx(|tx| {
                put_env(tx, env)?;
                put_vms(tx, vms)
            })
            .c(d!("commit environment plan"))
    }

    /// Commit a creation plan together with the reservation updates of the
    /// hosts it landed on: either the whole plan is durable or nothing is, so
    /// a mid-plan failure can never strand a saved plan without provisioning.
    pub fn put_planned_environment(&self, env: &Env, vms: &[Vm], hosts: &[Host]) -> Result<()> {
        self.conn
            .tx(|tx| {
                put_env(tx, env)?;
                put_vms(tx, vms)?;
                for host in hosts {
                    put_host(tx, host)?;
                }
                Ok(())
            })
            .c(d!("commit environment plan"))
    }

    pub fn get_env(&self, id: &str) -> Result<Option<Env>> {
        get_env(&mut self.conn.auto(), id)
    }

    pub fn remove_env(&self, id: &str) -> Result<()> {
        self.conn
            .exec("DELETE FROM envs WHERE id = $1", &[Text(id)])
            .c(d!("remove env"))?;
        Ok(())
    }

    pub fn list_envs(&self) -> Result<Vec<Env>> {
        query_all(&mut self.conn.auto(), "SELECT data FROM envs", &[])
    }

    pub fn env_count(&self) -> Result<usize> {
        count(&self.conn, "envs")
    }

    // ── VMs ─────────────────────────────────────────────────────────

    pub fn put_vm(&self, vm: &Vm) -> Result<()> {
        put_vm(&mut self.conn.auto(), vm)
    }

    pub fn get_vm(&self, id: &str) -> Result<Option<Vm>> {
        query_one(
            &mut self.conn.auto(),
            "SELECT data FROM vms WHERE id = $1",
            &[Text(id)],
        )
    }

    pub fn remove_vm(&self, id: &str) -> Result<()> {
        self.conn
            .exec("DELETE FROM vms WHERE id = $1", &[Text(id)])
            .c(d!("remove VM"))?;
        Ok(())
    }

    pub fn vm_count(&self) -> Result<usize> {
        count(&self.conn, "vms")
    }

    pub fn vms_by_env(&self, env_id: &str) -> Result<Vec<Vm>> {
        query_all(
            &mut self.conn.auto(),
            "SELECT data FROM vms WHERE env_id = $1",
            &[Text(env_id)],
        )
    }

    pub fn vms_by_host(&self, host_id: &str) -> Result<Vec<Vm>> {
        vms_by_host(&mut self.conn.auto(), host_id)
    }

    pub fn recovery_hosts(&self) -> Result<Vec<Host>> {
        recovery_rows(&mut self.conn.auto(), "hosts")
    }
    pub fn recovery_envs(&self) -> Result<Vec<Env>> {
        recovery_rows(&mut self.conn.auto(), "envs")
    }

    /// Explicitly forget an unreachable host, retaining an orphan report in the response.
    pub fn detach_host(&self, id: &str) -> Result<Vec<Vm>> {
        self.conn
            .tx(|tx| {
                let vms = vms_by_host(tx, id)?;
                for vm in &vms {
                    if let Some(mut env) = get_env(tx, &vm.env_id)? {
                        env.vm_ids.retain(|id| !vms.iter().any(|v| &v.id == id));
                        // A retained `deleting` state keeps the controller's cleanup
                        // retry alive for VMs on other hosts; detach only releases
                        // this host's tracking.
                        if env.state != EnvState::Deleting {
                            env.state = EnvState::Failed;
                        }
                        let note =
                            format!("host {id} detached; guests may still exist on that host");
                        env.error = Some(match env.error {
                            Some(previous) => format!("{previous}; {note}"),
                            None => note,
                        });
                        put_env(tx, &env)?;
                    }
                }
                tx.exec("DELETE FROM vms WHERE host_id=$1", &[Text(id)])
                    .c(d!("detach VM tracking"))?;
                remove_host(tx, id)?;
                Ok(vms)
            })
            .c(d!("commit detach"))
    }

    // ── Aggregate Status ────────────────────────────────────────────

    pub fn fleet_status(&self) -> Result<FleetStatus> {
        let hosts = self.list_hosts()?;
        let hosts_online = hosts
            .iter()
            .filter(|h| h.state == HostState::Online)
            .count() as u32;

        let (mut cpu_t, mut cpu_u) = (0u32, 0u32);
        let (mut mem_t, mut mem_u) = (0u32, 0u32);
        let (mut disk_t, mut disk_u) = (0u32, 0u32);
        for h in hosts.iter().filter(|h| h.state == HostState::Online) {
            cpu_t = cpu_t.saturating_add(h.resource.cpu_total);
            cpu_u = cpu_u.saturating_add(h.resource.cpu_used);
            mem_t = mem_t.saturating_add(h.resource.mem_total);
            mem_u = mem_u.saturating_add(h.resource.mem_used);
            disk_t = disk_t.saturating_add(h.resource.disk_total);
            disk_u = disk_u.saturating_add(h.resource.disk_used);
        }

        Ok(FleetStatus {
            hosts: hosts.len() as u32,
            hosts_online,
            total_vms: self.vm_count()? as u32,
            total_envs: self.env_count()? as u32,
            cpu_total: cpu_t,
            cpu_used: cpu_u,
            mem_total: mem_t,
            mem_used: mem_u,
            disk_total: disk_t,
            disk_used: disk_u,
        })
    }
}

// ── Statement helpers shared by autocommit and transactions ─────────

fn put_host(sql: &mut dyn Sql, host: &Host) -> Result<()> {
    let data = serde_json::to_string(host).c(d!("serialize host"))?;
    sql.upsert("hosts", &[("id", Text(&host.id))], &[("data", Text(&data))])
        .c(d!("put host"))
}

fn get_host(sql: &mut dyn Sql, id: &str) -> Result<Option<Host>> {
    query_one(sql, "SELECT data FROM hosts WHERE id = $1", &[Text(id)])
}

fn remove_host(sql: &mut dyn Sql, id: &str) -> Result<()> {
    sql.exec("DELETE FROM hosts WHERE id = $1", &[Text(id)])
        .c(d!("remove host"))?;
    Ok(())
}

fn put_env(sql: &mut dyn Sql, env: &Env) -> Result<()> {
    let data = serde_json::to_string(env).c(d!("serialize env"))?;
    sql.upsert("envs", &[("id", Text(&env.id))], &[("data", Text(&data))])
        .c(d!("put env"))
}

fn get_env(sql: &mut dyn Sql, id: &str) -> Result<Option<Env>> {
    query_one(sql, "SELECT data FROM envs WHERE id = $1", &[Text(id)])
}

const UPSERT_VM: &str = "INSERT INTO vms (id,env_id,host_id,data) VALUES ($1,$2,$3,$4)
    ON CONFLICT (id) DO UPDATE SET env_id=excluded.env_id, host_id=excluded.host_id, data=excluded.data";

fn put_vm(sql: &mut dyn Sql, vm: &Vm) -> Result<()> {
    write_vm(vm, |params| sql.exec(UPSERT_VM, params))
}

fn put_vms(tx: &mut Tx<'_, '_>, vms: &[Vm]) -> Result<()> {
    if vms.is_empty() {
        return Ok(());
    }
    let mut execute = tx.prepare_write(UPSERT_VM)?;
    for vm in vms {
        write_vm(vm, &mut execute)?;
    }
    Ok(())
}

fn write_vm(vm: &Vm, execute: impl FnOnce(&[Param<'_>]) -> Result<u64>) -> Result<()> {
    let data = serde_json::to_string(vm).c(d!("serialize VM"))?;
    execute(&[
        Text(&vm.id),
        Text(&vm.env_id),
        Text(&vm.host_id),
        Text(&data),
    ])
    .c(d!("put VM"))?;
    Ok(())
}

fn vms_by_host(sql: &mut dyn Sql, host_id: &str) -> Result<Vec<Vm>> {
    query_all(
        sql,
        "SELECT data FROM vms WHERE host_id = $1",
        &[Text(host_id)],
    )
}

fn count(conn: &Session, table: &str) -> Result<usize> {
    // `table` is a code constant, never user input.
    let row = conn
        .first(&format!("SELECT COUNT(*) FROM {table}"), &[])
        .c(d!(format!("count {table}")))?
        .ok_or_else(|| eg!(format!("count {table}: no result")))?;
    Ok(int(&row, 0)? as usize)
}

// ── Generic Query Helpers ───────────────────────────────────────────

fn recovery_rows<T: serde::de::DeserializeOwned>(sql: &mut dyn Sql, table: &str) -> Result<Vec<T>> {
    let rows = sql
        .query(&format!("SELECT id,data FROM {table}"), &[])
        .c(d!("read recovery"))?;
    let mut good = Vec::new();
    for row in rows {
        let (id, data) = (text(&row, 0)?, text(&row, 1)?);
        match serde_json::from_str(&data) {
            Ok(record) => good.push(record),
            Err(_) => {
                eprintln!("[ctl] unreadable {table} record {id}; retained for operator recovery")
            }
        }
    }
    Ok(good)
}

fn query_one<T: serde::de::DeserializeOwned>(
    sql: &mut dyn Sql,
    query: &str,
    params: &[ttcore::state::Param<'_>],
) -> Result<Option<T>> {
    match sql.first(query, params)? {
        Some(row) => Ok(Some(
            serde_json::from_str(&text(&row, 0)?).c(d!("deserialize"))?,
        )),
        None => Ok(None),
    }
}

fn query_all<T: serde::de::DeserializeOwned>(
    sql: &mut dyn Sql,
    query: &str,
    params: &[ttcore::state::Param<'_>],
) -> Result<Vec<T>> {
    sql.query(query, params)?
        .iter()
        .map(|row| serde_json::from_str(&text(row, 0)?).c(d!("deserialize")))
        .collect()
}

#[cfg(test)]
mod backup_migration_tests {
    use super::*;

    fn stored_vm(conn: &Session, id: &str) -> String {
        text(
            &conn
                .first("SELECT data FROM vms WHERE id=$1", &[Text(id)])
                .unwrap()
                .unwrap(),
            0,
        )
        .unwrap()
    }

    #[test]
    fn migration_assigns_stable_revisions_and_rolls_back_bad_records() {
        for corrupt in [false, true] {
            let conn = Store::open(":memory:").unwrap().session().unwrap();
            for ddl in [
                "CREATE TABLE _meta (key TEXT PRIMARY KEY,value TEXT NOT NULL)",
                "INSERT INTO _meta (key,value) VALUES ('schema_version','4')",
                "CREATE TABLE vms (id TEXT PRIMARY KEY,env_id TEXT NOT NULL,host_id TEXT NOT NULL,data TEXT NOT NULL)",
                "INSERT INTO vms (id,env_id,host_id,data) VALUES ('a','e','h','{\"id\":\"a\"}')",
            ] {
                conn.exec(ddl, &[]).unwrap();
            }
            if corrupt {
                conn.exec(
                    "INSERT INTO vms (id,env_id,host_id,data) VALUES ('b','e','h','not-json')",
                    &[],
                )
                .unwrap();
            }
            let result = Db::migrate(&conn);
            let saved = stored_vm(&conn, "a");
            if corrupt {
                assert!(result.is_err());
                assert_eq!(Db::get_schema_version(&conn).unwrap(), 4);
                assert_eq!(saved, "{\"id\":\"a\"}");
            } else {
                result.unwrap();
                let parsed: serde_json::Value = serde_json::from_str(&saved).unwrap();
                assert!(
                    uuid::Uuid::parse_str(parsed["backup"]["revision"].as_str().unwrap()).is_ok()
                );
                Db::migrate(&conn).unwrap();
                assert_eq!(saved, stored_vm(&conn, "a"));
            }
        }
    }

    #[test]
    fn interrupted_initial_migration_resumes_cleanly_on_reopen() {
        let conn = Store::open(":memory:").unwrap().session().unwrap();
        conn.exec(
            "CREATE TABLE _meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)",
            &[],
        )
        .unwrap();
        Db::migrate_v1(&conn).unwrap();
        assert_eq!(Db::get_schema_version(&conn).unwrap(), 1);
        Db::migrate(&conn).unwrap();
        assert_eq!(Db::get_schema_version(&conn).unwrap(), SCHEMA_VERSION);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn test_db() -> Db {
        Db::open(":memory:").unwrap()
    }

    fn make_host(id: &str) -> Host {
        Host {
            capability_report: None,
            error: None,
            image_sizes: Default::default(),
            capabilities: vec![],
            id: id.into(),
            addr: format!("{id}:9100"),
            resource: Resource {
                cpu_total: 8,
                mem_total: 16384,
                disk_total: 500_000,
                ..Default::default()
            },
            state: HostState::Online,
            engines: vec![Engine::Qemu],
            storage: Storage::File,
            images: vec![],
            registered_at: 1000,
        }
    }

    fn make_env(id: &str) -> Env {
        Env {
            id: id.into(),
            owner: "tester".into(),
            vm_ids: vec!["vm1".into()],
            created_at: 1000,
            expires_at: 2000,
            error: None,
            state: EnvState::Active,
        }
    }

    fn make_vm(id: &str, env_id: &str, host_id: &str) -> Vm {
        Vm {
            backup: Default::default(),
            ssh: None,
            pending_resources: None,
            id: id.into(),
            env_id: env_id.into(),
            host_id: host_id.into(),
            image: "ubuntu".into(),
            engine: Engine::Qemu,
            cpu: 2,
            mem: 1024,
            disk: 40960,
            ip: "10.10.0.1".into(),
            port_map: BTreeMap::new(),
            options: VmOptions::default(),
            error: None,
            state: VmState::Running,
            created_at: 1000,
        }
    }

    // ── Host CRUD ───────────────────────────────────────────────────

    #[test]
    fn detach_keeps_deleting_env_alive_for_remaining_host_cleanup() {
        let db = test_db();
        db.put_host(&make_host("h1")).unwrap();
        db.put_host(&make_host("h2")).unwrap();
        let mut env = make_env("env");
        env.vm_ids = vec!["v1".into(), "v2".into()];
        env.state = EnvState::Deleting;
        env.error = Some("cleanup incomplete: h2: injected".into());
        db.put_environment(
            &env,
            &[make_vm("v1", "env", "h1"), make_vm("v2", "env", "h2")],
        )
        .unwrap();
        let orphans = db.detach_host("h1").unwrap();
        assert_eq!(orphans.len(), 1);
        let env = db.get_env("env").unwrap().unwrap();
        assert_eq!(env.state, EnvState::Deleting);
        let error = env.error.unwrap();
        assert!(error.contains("cleanup incomplete: h2: injected"));
        assert!(error.contains("detached"));
        assert_eq!(env.vm_ids, vec!["v2".to_string()]);
        assert!(db.get_vm("v2").unwrap().is_some());
    }

    #[test]
    fn engine_sets_roundtrip_and_unknown_records_fail_without_mutation() {
        let db = test_db();
        let mut host = make_host("host");
        host.engines = vec![
            Engine::Qemu,
            Engine::Firecracker,
            Engine::Docker,
            Engine::Bhyve,
            Engine::Jail,
        ];
        db.put_host(&host).unwrap();
        assert_eq!(db.get_host("host").unwrap().unwrap().engines, host.engines);
        for engine in &host.engines {
            let mut vm = make_vm(&engine.to_string(), "env", "host");
            vm.engine = *engine;
            vm.state = VmState::Stopped;
            db.put_vm(&vm).unwrap();
            assert_eq!(db.get_vm(&vm.id).unwrap().unwrap().engine, *engine);
        }
        let mut old = serde_json::to_value(&host).unwrap();
        old["engines"] = serde_json::json!(["unsupported-engine"]);
        let original = old.to_string();
        db.conn
            .exec(
                "UPDATE hosts SET data=$1 WHERE id='host'",
                &[Text(&original)],
            )
            .unwrap();
        assert!(db.get_host("host").is_err());
        assert!(db.list_hosts().is_err());
        let stored = text(
            &db.conn
                .first("SELECT data FROM hosts WHERE id='host'", &[])
                .unwrap()
                .unwrap(),
            0,
        )
        .unwrap();
        assert_eq!(stored, original);
        assert_eq!(db.vm_count().unwrap(), host.engines.len());
    }

    #[test]
    fn host_crud() {
        let db = test_db();
        assert_eq!(db.host_count().unwrap(), 0);

        let h = make_host("h1");
        db.put_host(&h).unwrap();

        assert_eq!(db.host_count().unwrap(), 1);
        let got = db.get_host("h1").unwrap().unwrap();
        assert_eq!(got.id, "h1");
        assert_eq!(got.resource.cpu_total, 8);

        db.remove_host("h1").unwrap();
        assert!(db.get_host("h1").unwrap().is_none());
        assert_eq!(db.host_count().unwrap(), 0);
    }

    #[test]
    fn host_list() {
        let db = test_db();
        db.put_host(&make_host("h1")).unwrap();
        db.put_host(&make_host("h2")).unwrap();
        let hosts = db.list_hosts().unwrap();
        assert_eq!(hosts.len(), 2);
    }

    #[test]
    fn host_upsert() {
        let db = test_db();
        let mut h = make_host("h1");
        db.put_host(&h).unwrap();
        h.state = HostState::Offline;
        db.put_host(&h).unwrap();
        assert_eq!(db.host_count().unwrap(), 1);
        let got = db.get_host("h1").unwrap().unwrap();
        assert_eq!(got.state, HostState::Offline);
    }

    // ── Env CRUD ────────────────────────────────────────────────────

    #[test]
    fn env_crud() {
        let db = test_db();
        let e = make_env("env1");
        db.put_env(&e).unwrap();

        assert_eq!(db.env_count().unwrap(), 1);
        let got = db.get_env("env1").unwrap().unwrap();
        assert_eq!(got.owner, "tester");

        db.remove_env("env1").unwrap();
        assert!(db.get_env("env1").unwrap().is_none());
    }

    #[test]
    fn env_list() {
        let db = test_db();
        db.put_env(&make_env("e1")).unwrap();
        db.put_env(&make_env("e2")).unwrap();
        db.put_env(&make_env("e3")).unwrap();
        assert_eq!(db.list_envs().unwrap().len(), 3);
    }

    // ── VM CRUD ─────────────────────────────────────────────────────

    #[test]
    fn vm_crud() {
        let db = test_db();
        let vm = make_vm("vm1", "env1", "h1");
        db.put_vm(&vm).unwrap();

        assert_eq!(db.vm_count().unwrap(), 1);
        let got = db.get_vm("vm1").unwrap().unwrap();
        assert_eq!(got.image, "ubuntu");

        db.remove_vm("vm1").unwrap();
        assert!(db.get_vm("vm1").unwrap().is_none());
    }

    #[test]
    fn vms_by_env() {
        let db = test_db();
        db.put_vm(&make_vm("v1", "env1", "h1")).unwrap();
        db.put_vm(&make_vm("v2", "env1", "h1")).unwrap();
        db.put_vm(&make_vm("v3", "env2", "h1")).unwrap();

        let vms = db.vms_by_env("env1").unwrap();
        assert_eq!(vms.len(), 2);

        let vms = db.vms_by_env("env2").unwrap();
        assert_eq!(vms.len(), 1);

        let vms = db.vms_by_env("nonexistent").unwrap();
        assert!(vms.is_empty());
    }

    #[test]
    fn vms_by_host() {
        let db = test_db();
        db.put_vm(&make_vm("v1", "e1", "h1")).unwrap();
        db.put_vm(&make_vm("v2", "e1", "h2")).unwrap();

        assert_eq!(db.vms_by_host("h1").unwrap().len(), 1);
        assert_eq!(db.vms_by_host("h2").unwrap().len(), 1);
        assert!(db.vms_by_host("h3").unwrap().is_empty());
    }

    // ── Fleet Status ────────────────────────────────────────────────

    #[test]
    fn fleet_status_aggregates() {
        let db = test_db();
        let mut h1 = make_host("h1");
        h1.resource.cpu_used = 2;
        h1.resource.mem_used = 4096;
        db.put_host(&h1).unwrap();

        let mut h2 = make_host("h2");
        h2.state = HostState::Offline;
        db.put_host(&h2).unwrap();

        db.put_env(&make_env("e1")).unwrap();
        db.put_vm(&make_vm("v1", "e1", "h1")).unwrap();

        let status = db.fleet_status().unwrap();
        assert_eq!(status.hosts, 2);
        assert_eq!(status.hosts_online, 1);
        assert_eq!(status.total_envs, 1);
        assert_eq!(status.total_vms, 1);
        assert_eq!(status.cpu_total, 8); // Only online capacity is usable.
        assert_eq!(status.cpu_used, 2);
    }

    #[test]
    fn fleet_status_saturates_large_multi_host_budgets() {
        let db = test_db();
        for id in ["h1", "h2"] {
            let mut h = make_host(id);
            h.resource = Resource {
                cpu_total: 3_000_000_000,
                cpu_used: 2_500_000_000,
                mem_total: 3_000_000_000,
                mem_used: 2_500_000_000,
                disk_total: 3_000_000_000,
                disk_used: 2_500_000_000,
                vm_count: 1,
            };
            db.put_host(&h).unwrap();
        }
        let status = db.fleet_status().unwrap();
        assert_eq!(status.cpu_total, u32::MAX);
        assert_eq!(status.cpu_used, u32::MAX);
        assert_eq!(status.mem_total, u32::MAX);
        assert_eq!(status.mem_used, u32::MAX);
        assert_eq!(status.disk_total, u32::MAX);
        assert_eq!(status.disk_used, u32::MAX);
    }
}
