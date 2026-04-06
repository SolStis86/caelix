//! ENU fusion frame helpers.

use crate::config::schema::EnuOrigin;

/// Site ENU tangent plane definition (from config).
#[derive(Debug, Clone)]
pub struct EnuSiteFrame {
    pub site_id: String,
    pub origin: EnuOrigin,
}

impl EnuSiteFrame {
    #[must_use]
    pub fn new(site_id: impl Into<String>, origin: EnuOrigin) -> Self {
        Self {
            site_id: site_id.into(),
            origin,
        }
    }
}
