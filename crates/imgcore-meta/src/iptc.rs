use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Container for IPTC metadata fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IptcData {
    pub fields: BTreeMap<String, String>,
}
