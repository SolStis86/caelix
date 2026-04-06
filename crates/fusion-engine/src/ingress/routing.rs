//! Static sector routing using [`SectorGeometry`](crate::config::SectorGeometry).

use crate::config::{EngineConfig, SectorDef, SectorGeometry};
use crate::contracts::ObservationEnvelope;
use thiserror::Error;

/// Failed to assign a sector (deterministic rules; no silent fallbacks when sectors exist).
#[derive(Debug, Error, PartialEq, Eq, Clone)]
pub enum RoutingError {
    #[error("position_hint_enu_m is required when sectors are configured")]
    NoPositionHint,
    #[error("position lies outside all configured sectors")]
    OutsideAllSectors,
}

/// True if (east, north) lies inside the sector geometry (2D; ignores up).
fn point_in_geometry(east_m: f64, north_m: f64, geometry: &SectorGeometry) -> bool {
    match geometry {
        SectorGeometry::EnuAxisAlignedBox {
            min_east_m,
            min_north_m,
            max_east_m,
            max_north_m,
        } => east_m >= *min_east_m && east_m <= *max_east_m && north_m >= *min_north_m && north_m <= *max_north_m,
    }
}

/// Sectors containing the point, unsorted.
fn matching_sectors<'a>(
    east_m: f64,
    north_m: f64,
    sectors: &'a [SectorDef],
) -> Vec<&'a SectorDef> {
    sectors
        .iter()
        .filter(|s| point_in_geometry(east_m, north_m, &s.geometry))
        .collect()
}

/// Resolve sector id for an observation.
///
/// - No sectors configured → `"default"`.
/// - Sectors configured → requires `position_hint_enu_m`; picks lexicographically first sector id among matches (deterministic tie-break).
#[must_use]
pub fn sector_for_observation(
    config: &EngineConfig,
    obs: &ObservationEnvelope,
) -> Result<String, RoutingError> {
    if config.sectors.is_empty() {
        return Ok("default".to_string());
    }
    let Some(hint) = obs.position_hint_enu_m else {
        return Err(RoutingError::NoPositionHint);
    };
    let east_m = hint[0];
    let north_m = hint[1];
    let mut m = matching_sectors(east_m, north_m, &config.sectors);
    if m.is_empty() {
        return Err(RoutingError::OutsideAllSectors);
    }
    m.sort_by_key(|s| s.id.as_str());
    Ok(m[0].id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        EnuOrigin, EngineConfig, FusionFrame, FusionFrameKind, SectorDef, SectorGeometry, SiteConfig,
    };
    use crate::contracts::{FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality};
    use time::macros::datetime;

    fn cfg_one_sector() -> EngineConfig {
        let mut c = EngineConfig::default();
        c.site = SiteConfig {
            id: "s".to_string(),
            fusion_frame: FusionFrame {
                kind: FusionFrameKind::Enu,
                origin: Some(EnuOrigin {
                    lat_deg: 0.0,
                    lon_deg: 0.0,
                    alt_m: 0.0,
                }),
            },
        };
        c.sectors = vec![SectorDef {
            id: "north".to_string(),
            geometry: SectorGeometry::EnuAxisAlignedBox {
                min_east_m: 0.0,
                min_north_m: 0.0,
                max_east_m: 1000.0,
                max_north_m: 1000.0,
            },
        }];
        c
    }

    fn obs_at(e: f64, n: f64) -> ObservationEnvelope {
        ObservationEnvelope {
            schema_version: "observation-envelope-v1.0".to_string(),
            observation_id: "o1".to_string(),
            sensor_id: "r1".to_string(),
            sensor_modality: SensorModality::Radar,
            observed_at: datetime!(2026-04-05 21:00:00 UTC),
            ingested_at: datetime!(2026-04-05 21:00:01 UTC),
            frame_ref: FrameRef::SensorLocal {
                sensor_mount_id: "m".to_string(),
            },
            measurement: Measurement::Radar(RadarMeasurement {
                azimuth_rad: Some(0.0),
                ..Default::default()
            }),
            quality: Quality {
                score: 0.5,
                degraded: false,
            },
            entity_hint: None,
            trust_score: None,
            transform_chain_version: None,
            metadata: None,
            extensions: vec![],
            classification_hypotheses: None,
            source_latency_ms: None,
            calibration_bundle_version: None,
            position_hint_enu_m: Some([e, n, 0.0]),
        }
    }

    #[test]
    fn inside_sector() {
        let c = cfg_one_sector();
        assert_eq!(sector_for_observation(&c, &obs_at(10.0, 10.0)), Ok("north".to_string()));
    }

    #[test]
    fn outside_sector() {
        let c = cfg_one_sector();
        assert_eq!(
            sector_for_observation(&c, &obs_at(2000.0, 10.0)),
            Err(RoutingError::OutsideAllSectors)
        );
    }

    #[test]
    fn overlap_picks_lexicographic_first() {
        let mut c = cfg_one_sector();
        c.sectors.push(SectorDef {
            id: "alpha".to_string(),
            geometry: SectorGeometry::EnuAxisAlignedBox {
                min_east_m: 0.0,
                min_north_m: 0.0,
                max_east_m: 500.0,
                max_north_m: 500.0,
            },
        });
        c.sectors.push(SectorDef {
            id: "zebra".to_string(),
            geometry: SectorGeometry::EnuAxisAlignedBox {
                min_east_m: 0.0,
                min_north_m: 0.0,
                max_east_m: 500.0,
                max_north_m: 500.0,
            },
        });
        assert_eq!(sector_for_observation(&c, &obs_at(100.0, 100.0)), Ok("alpha".to_string()));
    }

    #[test]
    fn no_hint_when_sectors_configured() {
        let c = cfg_one_sector();
        let mut o = obs_at(10.0, 10.0);
        o.position_hint_enu_m = None;
        assert_eq!(sector_for_observation(&c, &o), Err(RoutingError::NoPositionHint));
    }
}
