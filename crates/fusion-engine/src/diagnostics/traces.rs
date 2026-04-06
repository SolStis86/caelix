//! Serializable decision trail for ingest / association / correlation.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionRecord {
    pub stage: String,
    pub detail: String,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionTrace {
    pub records: Vec<DecisionRecord>,
}

impl DecisionTrace {
    pub fn push(
        &mut self,
        stage: impl Into<String>,
        detail: impl Into<String>,
        at: OffsetDateTime,
    ) {
        self.records.push(DecisionRecord {
            stage: stage.into(),
            detail: detail.into(),
            at,
        });
    }
}
