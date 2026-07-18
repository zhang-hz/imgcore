use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Container for IPTC metadata fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IptcData {
    /// Map of IPTC field keys (e.g. `"By-line"`) to their string values.
    pub fields: BTreeMap<String, String>,
}
