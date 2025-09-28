use serde::{Deserialize, Serialize};
use up_rust::UUri;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SensorType {
    LaneInvasion,
    Collision,
    ObstacleDetection,
    Image,
    RadarMeasurement,
    LidarMeasurement,
    ImuMeasurement,
}

#[derive(Serialize, Deserialize)]
pub struct SensorUpConfig {
    pub sensor_type: SensorType,
    pub role_name: String,
    pub uuri_authority_name: String,
    pub uuri_ue_id: u32,
    pub uuri_ue_version_major: u32,
    pub uuri_resource_id: u32,
}

#[derive(Debug)]
pub struct SensorUUri {
    pub sensor_type: SensorType,
    pub role_name: String,
    pub uuri: UUri,
}

impl From<SensorUpConfig> for UUri {
    fn from(v: SensorUpConfig) -> UUri {
        UUri {
            authority_name: v.uuri_authority_name,
            ue_id: v.uuri_ue_id,
            ue_version_major: v.uuri_ue_version_major,
            resource_id: v.uuri_resource_id,
            ..Default::default()
        }
    }
}

impl From<&SensorUpConfig> for SensorUUri {
    fn from(v: &SensorUpConfig) -> SensorUUri {
        SensorUUri {
            sensor_type: v.sensor_type.clone(),
            role_name: v.role_name.clone(),
            uuri: UUri {
                authority_name: v.uuri_authority_name.clone(),
                ue_id: v.uuri_ue_id,
                ue_version_major: v.uuri_ue_version_major,
                resource_id: v.uuri_resource_id,
                ..Default::default()
            },
        }
    }
}

impl From<SensorUpConfig> for SensorUUri {
    fn from(v: SensorUpConfig) -> SensorUUri {
        (&v).into()
    }
}

#[derive(Serialize, Deserialize)]
pub struct SensorUpConfigFile {
    pub sensors: Vec<SensorUpConfig>,
}
