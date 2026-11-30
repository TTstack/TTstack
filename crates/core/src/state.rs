//! Embedded SQL state store shared by the agent and the controller.
//!
//! State lives in an [mqlite](https://docs.rs/mqlite) database directory.
//! One [`Store`] is the process-wide handle; every [`Session`] owns an
//! independent connection, so a reader gets a consistent snapshot while a
//! writer on another session is mutating.
//!
//! SQL uses positional `$n` parameters and one statement per call.

use mqlite::{Connection, Database, DatabaseOptions, ErrorKind, Mode, OwnedRow, ValueRef};
use ruc::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

pub use mqlite::{OwnedRow as Row, ValueRef as Param};

/// Cache budget. Fleet and VM records are small JSON documents, so the 1 GiB
/// mqlite default would only inflate the resident set.
const CACHE_BYTES: usize = 32 << 20;

fn mq(context: &'static str) -> impl FnOnce(mqlite::Error) -> Box<dyn RucError> {
    move |e| eg!(format!("{context}: {e}"))
}

/// Process-wide handle to one state database.
#[derive(Clone)]
pub struct Store {
    db: Database,
    // Dropped after `db`; keeps an in-memory (temporary) database alive.
    _temp: Option<Arc<tempfile::TempDir>>,
}

impl Store {
    /// Open the database directory at `path`, creating it when absent.
    ///
    /// `":memory:"` creates a throw-away database in a temporary directory
    /// that is removed when the last clone of the store is dropped.
    pub fn open(path: &str) -> Result<Self> {
        let (path, temp) = if path == ":memory:" {
            let dir = tempfile::tempdir().c(d!("create temporary state directory"))?;
            (dir.path().join("state"), Some(Arc::new(dir)))
        } else {
            (PathBuf::from(path), None)
        };
        if path.is_file() {
            return Err(eg!(format!(
                "{} is a file, not an mqlite state directory; state written by a SQLite-based \
                 release cannot be read by this release",
                path.display()
            )));
        }
        let mut options = DatabaseOptions::default();
        options.cache_size = CACHE_BYTES;
        let db = if path.exists() {
            Database::open(&path, options)
        } else {
            Database::create_new(&path, options)
        }
        .map_err(mq("open state database"))?;
        Ok(Self { db, _temp: temp })
    }

    /// Open an independent connection. Use one per thread or request.
    pub fn session(&self) -> Result<Session> {
        let conn = self.db.connect().map_err(mq("connect state database"))?;
        Ok(Session {
            conn: Mutex::new(conn),
            store: self.clone(),
        })
    }
}

/// One SQL connection. Statements through [`Session`] run in autocommit mode;
/// use [`Session::tx`] to group them atomically.
pub struct Session {
    // Dropped before `store` so the connection releases the database first.
    conn: Mutex<Connection>,
    store: Store,
}

impl Session {
    pub fn store(&self) -> &Store {
        &self.store
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Autocommit statement runner holding the connection until dropped.
    pub fn auto(&self) -> Auto<'_> {
        Auto(self.lock())
    }

    pub fn exec(&self, sql: &str, args: &[ValueRef<'_>]) -> Result<u64> {
        self.auto().exec(sql, args)
    }

    pub fn query(&self, sql: &str, args: &[ValueRef<'_>]) -> Result<Vec<OwnedRow>> {
        self.auto().query(sql, args)
    }

    /// At most one row; a second matching row is an error.
    pub fn first(&self, sql: &str, args: &[ValueRef<'_>]) -> Result<Option<OwnedRow>> {
        self.auto().first(sql, args)
    }

    pub fn upsert(
        &self,
        table: &str,
        key: &[(&str, ValueRef<'_>)],
        vals: &[(&str, ValueRef<'_>)],
    ) -> Result<()> {
        self.auto().upsert(table, key, vals)
    }

    /// Run `body` in one serializable read-write transaction. The transaction
    /// commits when `body` returns `Ok` and rolls back otherwise.
    pub fn tx<T>(&self, body: impl FnOnce(&mut Tx<'_, '_>) -> Result<T>) -> Result<T> {
        let mut conn = self.lock();
        let mut failure: Option<Box<dyn RucError>> = None;
        let outcome = conn.with_transaction(Mode::ReadWrite, |tx| match body(&mut Tx(tx)) {
            Ok(value) => Ok(value),
            Err(e) => {
                failure = Some(e);
                Err(mqlite::Error::application("transaction aborted"))
            }
        });
        match outcome {
            Ok(value) => Ok(value),
            Err(e) => Err(failure
                .take()
                .unwrap_or_else(|| eg!(format!("transaction: {e}")))),
        }
    }

    /// True when the database has no table named `name`.
    pub fn table_missing(&self, name: &str) -> Result<bool> {
        // `name` is a code constant, never user input.
        let sql = format!("SELECT * FROM {name} LIMIT 0");
        let mut conn = self.lock();
        let outcome = conn.query(sql.as_str(), &[]).map(drop);
        match outcome {
            Ok(()) => Ok(false),
            Err(e) if e.kind() == ErrorKind::TableNotFound => Ok(true),
            Err(e) => Err(eg!(format!("probe table {name}: {e}"))),
        }
    }
}

/// Statement runner shared by autocommit ([`Auto`]) and transactions ([`Tx`]).
pub trait Sql {
    fn exec(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<u64>;
    fn query(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<Vec<OwnedRow>>;
    fn first(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<Option<OwnedRow>>;

    /// Insert a row or update its value columns on a conflict with `key`.
    /// Table and column identifiers come from the caller's schema.
    fn upsert(
        &mut self,
        table: &str,
        key: &[(&str, ValueRef<'_>)],
        vals: &[(&str, ValueRef<'_>)],
    ) -> Result<()> {
        let mut columns = Vec::new();
        let mut args: Vec<ValueRef<'_>> = Vec::new();
        for (column, value) in key.iter().chain(vals.iter()) {
            columns.push(*column);
            args.push(*value);
        }
        let marks: Vec<String> = (1..=args.len()).map(|i| format!("${i}")).collect();
        let keys: Vec<_> = key.iter().map(|(column, _)| *column).collect();
        let assignments: Vec<_> = vals
            .iter()
            .map(|(column, _)| format!("{column}=excluded.{column}"))
            .collect();
        let insert = format!(
            "INSERT INTO {table} ({}) VALUES ({}) ON CONFLICT ({}) DO UPDATE SET {}",
            columns.join(","),
            marks.join(","),
            keys.join(","),
            assignments.join(",")
        );
        self.exec(&insert, &args).map(|_| ())
    }
}

fn drain(mut rows: mqlite::Rows<'_>) -> mqlite::Result<Vec<OwnedRow>> {
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push(row.to_owned());
    }
    Ok(out)
}

/// Autocommit runner; see [`Session::auto`].
pub struct Auto<'a>(MutexGuard<'a, Connection>);

impl Sql for Auto<'_> {
    fn exec(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<u64> {
        self.0.execute(sql, args).map_err(mq("execute"))
    }
    fn query(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<Vec<OwnedRow>> {
        let rows = self.0.query(sql, args).map_err(mq("query"))?;
        drain(rows).map_err(mq("read rows"))
    }
    fn first(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<Option<OwnedRow>> {
        self.0.query_optional(sql, args).map_err(mq("query"))
    }
}

/// Transaction runner; see [`Session::tx`].
pub struct Tx<'a, 'c>(&'a mut mqlite::Transaction<'c>);

impl Tx<'_, '_> {
    /// Enumerate SQL tables in this transaction's snapshot.
    pub fn table_names(&mut self) -> Result<Vec<String>> {
        self.0.table_names().map_err(mq("list state tables"))
    }

    /// Prepare a write once and execute it repeatedly within this transaction.
    pub fn prepare_write(
        &mut self,
        sql: &str,
    ) -> Result<impl FnMut(&[Param<'_>]) -> Result<u64> + '_> {
        let statement = self.0.prepare(sql).map_err(mq("prepare write"))?;
        Ok(move |args: &[Param<'_>]| self.0.execute(&statement, args).map_err(mq("execute")))
    }
}

impl Sql for Tx<'_, '_> {
    fn exec(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<u64> {
        self.0.execute(sql, args).map_err(mq("execute"))
    }
    fn query(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<Vec<OwnedRow>> {
        let rows = self.0.query(sql, args).map_err(mq("query"))?;
        drain(rows).map_err(mq("read rows"))
    }
    fn first(&mut self, sql: &str, args: &[ValueRef<'_>]) -> Result<Option<OwnedRow>> {
        self.0.query_optional(sql, args).map_err(mq("query"))
    }
}

/// Column `i` as owned text.
pub fn text(row: &OwnedRow, i: usize) -> Result<String> {
    match row.get(i) {
        Some(ValueRef::Text(v)) => Ok(v.to_owned()),
        other => Err(eg!(format!("column {i} is not text: {other:?}"))),
    }
}

/// Column `i` as a 64-bit integer.
pub fn int(row: &OwnedRow, i: usize) -> Result<i64> {
    match row.get(i) {
        Some(ValueRef::BigInt(v)) => Ok(v),
        Some(ValueRef::Integer(v)) => Ok(i64::from(v)),
        other => Err(eg!(format!("column {i} is not an integer: {other:?}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ValueRef::Text;

    fn session() -> Session {
        let session = Store::open(":memory:").unwrap().session().unwrap();
        session
            .exec("CREATE TABLE kv (k TEXT PRIMARY KEY, v TEXT NOT NULL)", &[])
            .unwrap();
        session
    }

    fn value(session: &Session, key: &str) -> Option<String> {
        session
            .first("SELECT v FROM kv WHERE k=$1", &[Text(key)])
            .unwrap()
            .map(|row| text(&row, 0).unwrap())
    }

    #[test]
    fn upsert_inserts_then_replaces() {
        let s = session();
        s.upsert("kv", &[("k", Text("a"))], &[("v", Text("1"))])
            .unwrap();
        s.upsert("kv", &[("k", Text("a"))], &[("v", Text("2"))])
            .unwrap();
        assert_eq!(value(&s, "a").as_deref(), Some("2"));
        assert_eq!(s.query("SELECT k FROM kv", &[]).unwrap().len(), 1);
    }

    #[test]
    fn failed_transaction_rolls_back_and_keeps_the_error() {
        let s = session();
        let result: Result<()> = s.tx(|tx| {
            tx.upsert("kv", &[("k", Text("a"))], &[("v", Text("1"))])?;
            Err(eg!("boom"))
        });
        assert!(result.unwrap_err().to_string().contains("boom"));
        assert_eq!(value(&s, "a"), None);
        s.tx(|tx| tx.upsert("kv", &[("k", Text("b"))], &[("v", Text("1"))]))
            .unwrap();
        assert_eq!(value(&s, "b").as_deref(), Some("1"));
    }

    #[test]
    fn reader_session_sees_committed_state_without_blocking_the_writer() {
        let writer = session();
        let reader = writer.store().session().unwrap();
        writer
            .upsert("kv", &[("k", Text("a"))], &[("v", Text("1"))])
            .unwrap();
        assert_eq!(value(&reader, "a").as_deref(), Some("1"));
        writer
            .upsert("kv", &[("k", Text("a"))], &[("v", Text("2"))])
            .unwrap();
        assert_eq!(value(&reader, "a").as_deref(), Some("2"));
    }

    #[test]
    fn refuses_a_legacy_state_file_without_touching_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("agent.db");
        std::fs::write(&path, b"SQLite format 3\0").unwrap();
        let error = Store::open(path.to_str().unwrap()).err().unwrap();
        assert!(error.to_string().contains("not an mqlite state directory"));
        assert_eq!(std::fs::read(&path).unwrap(), b"SQLite format 3\0");
    }

    #[test]
    fn detects_missing_tables_and_survives_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db");
        let path = path.to_str().unwrap();
        {
            let s = Store::open(path).unwrap().session().unwrap();
            assert!(s.table_missing("kv").unwrap());
            s.exec("CREATE TABLE kv (k TEXT PRIMARY KEY, v TEXT NOT NULL)", &[])
                .unwrap();
            assert!(!s.table_missing("kv").unwrap());
            s.upsert("kv", &[("k", Text("a"))], &[("v", Text("1"))])
                .unwrap();
        }
        let s = Store::open(path).unwrap().session().unwrap();
        assert_eq!(value(&s, "a").as_deref(), Some("1"));
    }
}
