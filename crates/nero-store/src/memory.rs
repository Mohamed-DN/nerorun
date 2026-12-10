use std::collections::BTreeMap;
use std::sync::Mutex;

use nero_core::RunId;
use nero_log::SignedEvent;
use serde::{Serialize, de::DeserializeOwned};

use crate::{Result, Store, StoreError};

/// In-memory store for tests and simulations. Same contract as the Turso store.
#[derive(Debug, Default)]
pub struct MemoryStore {
    runs: Mutex<BTreeMap<RunId, Vec<String>>>,
}

impl Store for MemoryStore {
    async fn append<P: Serialize + Sync>(&self, run: RunId, event: &SignedEvent<P>) -> Result<()> {
        let body = serde_json::to_string(event)?;
        let mut runs = self.runs.lock().expect("store lock");
        let log = runs.entry(run).or_default();
        let expected = log.len() as u64 + 1;
        if event.seq != expected {
            return Err(StoreError::OutOfSequence {
                expected,
                found: event.seq,
            });
        }
        log.push(body);
        Ok(())
    }

    async fn load<P: DeserializeOwned + Send>(&self, run: RunId) -> Result<Vec<SignedEvent<P>>> {
        let bodies = self
            .runs
            .lock()
            .expect("store lock")
            .get(&run)
            .cloned()
            .unwrap_or_default();
        bodies
            .iter()
            .map(|b| Ok(serde_json::from_str(b)?))
            .collect()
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
            .map(serde_json::to_string)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut runs = self.runs.lock().expect("store lock");
        let log = runs.entry(run).or_default();
        crate::check_base(log.last().map(String::as_str), based_on)?;
        crate::check_replacement(log.len() as u64, from, events)?;
        log.truncate(usize::try_from(from - 1).unwrap_or(usize::MAX));
        log.extend(bodies);
        Ok(())
    }

    async fn runs(&self) -> Result<Vec<RunId>> {
        Ok(self
            .runs
            .lock()
            .expect("store lock")
            .keys()
            .copied()
            .collect())
    }
}
