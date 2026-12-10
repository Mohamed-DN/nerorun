use std::path::Path;

use nero_core::RunId;
use nero_log::SignedEvent;
use serde::{Serialize, de::DeserializeOwned};

use crate::{Result, Store, StoreError};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS events (
    run  TEXT    NOT NULL,
    seq  INTEGER NOT NULL,
    body TEXT    NOT NULL,
    PRIMARY KEY (run, seq)
);";

/// Event store on Turso Database (Rust rewrite of SQLite, ADR 0002).
/// Events are stored as JSON text so the file stays inspectable with any SQLite tool.
pub struct TursoStore {
    _db: turso::Database,
    conn: turso::Connection,
}

impl std::fmt::Debug for TursoStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TursoStore")
    }
}

fn db(e: turso::Error) -> StoreError {
    StoreError::Db(e.to_string())
}

impl TursoStore {
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_string_lossy().into_owned();
        let database = turso::Builder::new_local(&path).build().await.map_err(db)?;
        let conn = database.connect().map_err(db)?;
        // Durability over speed: every committed event survives power loss.
        conn.pragma_update("synchronous", "FULL")
            .await
            .map_err(db)?;
        conn.execute_batch(SCHEMA).await.map_err(db)?;
        Ok(Self {
            _db: database,
            conn,
        })
    }

    async fn last_seq(&self, run: RunId) -> Result<u64> {
        let mut rows = self
            .conn
            .query(
                "SELECT COALESCE(MAX(seq), 0) FROM events WHERE run = ?1",
                (run.to_string(),),
            )
            .await
            .map_err(db)?;
        let row = rows.next().await.map_err(db)?;
        let max = row
            .and_then(|r| r.get_value(0).ok())
            .and_then(|v| v.as_integer().copied())
            .unwrap_or(0);
        Ok(u64::try_from(max).unwrap_or(0))
    }

    /// The last seq of `run` and the body stored there (0 and `None` for an empty run).
    async fn last_event(&self, run: RunId) -> Result<(u64, Option<String>)> {
        let mut rows = self
            .conn
            .query(
                "SELECT seq, body FROM events WHERE run = ?1 ORDER BY seq DESC LIMIT 1",
                (run.to_string(),),
            )
            .await
            .map_err(db)?;
        let Some(row) = rows.next().await.map_err(db)? else {
            return Ok((0, None));
        };
        let seq = row
            .get_value(0)
            .ok()
            .and_then(|v| v.as_integer().copied())
            .and_then(|s| u64::try_from(s).ok())
            .unwrap_or(0);
        let body = row.get_value(1).map_err(db)?;
        Ok((seq, body.as_text().map(ToOwned::to_owned)))
    }
}

impl Store for TursoStore {
    async fn append<P: Serialize + Sync>(&self, run: RunId, event: &SignedEvent<P>) -> Result<()> {
        let expected = self.last_seq(run).await? + 1;
        if event.seq != expected {
            return Err(StoreError::OutOfSequence {
                expected,
                found: event.seq,
            });
        }
        let body = serde_json::to_string(event)?;
        let seq = i64::try_from(event.seq).map_err(|e| StoreError::Db(e.to_string()))?;
        self.conn
            .execute(
                "INSERT INTO events (run, seq, body) VALUES (?1, ?2, ?3)",
                (run.to_string(), seq, body),
            )
            .await
            .map_err(db)?;
        Ok(())
    }

    async fn load<P: DeserializeOwned + Send>(&self, run: RunId) -> Result<Vec<SignedEvent<P>>> {
        let mut rows = self
            .conn
            .query(
                "SELECT body FROM events WHERE run = ?1 ORDER BY seq",
                (run.to_string(),),
            )
            .await
            .map_err(db)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(db)? {
            let value = row.get_value(0).map_err(db)?;
            let body = value
                .as_text()
                .ok_or_else(|| StoreError::Db("event body is not text".into()))?;
            out.push(serde_json::from_str(body)?);
        }
        Ok(out)
    }

    async fn replace_from<P: Serialize + Sync>(
        &self,
        run: RunId,
        from: u64,
        based_on: &str,
        events: &[SignedEvent<P>],
    ) -> Result<()> {
        let bodies = events
            .iter()
            .map(|e| {
                Ok((
                    i64::try_from(e.seq).map_err(|x| StoreError::Db(x.to_string()))?,
                    serde_json::to_string(e)?,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        let first = i64::try_from(from).map_err(|e| StoreError::Db(e.to_string()))?;
        self.conn.execute("BEGIN IMMEDIATE", ()).await.map_err(db)?;
        let written = async {
            // Checked inside the transaction: no other writer can slip an event in between.
            let (last, body) = self.last_event(run).await?;
            crate::check_base(body.as_deref(), based_on)?;
            crate::check_replacement(last, from, events)?;
            self.conn
                .execute(
                    "DELETE FROM events WHERE run = ?1 AND seq >= ?2",
                    (run.to_string(), first),
                )
                .await
                .map_err(db)?;
            for (seq, body) in bodies {
                self.conn
                    .execute(
                        "INSERT INTO events (run, seq, body) VALUES (?1, ?2, ?3)",
                        (run.to_string(), seq, body),
                    )
                    .await
                    .map_err(db)?;
            }
            Ok::<_, StoreError>(())
        }
        .await;
        match written {
            Ok(()) => self
                .conn
                .execute("COMMIT", ())
                .await
                .map(|_| ())
                .map_err(db),
            Err(e) => {
                let _ = self.conn.execute("ROLLBACK", ()).await;
                Err(e)
            }
        }
    }

    async fn runs(&self) -> Result<Vec<RunId>> {
        let mut rows = self
            .conn
            .query("SELECT DISTINCT run FROM events ORDER BY run", ())
            .await
            .map_err(db)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(db)? {
            let value = row.get_value(0).map_err(db)?;
            if let Some(text) = value.as_text() {
                out.push(
                    text.parse::<RunId>()
                        .map_err(|e| StoreError::Db(e.to_string()))?,
                );
            }
        }
        Ok(out)
    }
}
