use clap::Parser;
use ego_vehicle_sensor_mock::{Args, SensorType, SensorUUri, SensorUpConfigFile};
use ego_vehicle_sensor_mock::{
    stubbed_collision, stubbed_image, stubbed_lane_invasion, stubbed_lidar,
    stubbed_obstacle_detection, stubbed_radar, stubbed_imu_measurement,
};
use std::fs;
use std::thread;
use std::time::Duration;
use up_rust::{UMessageBuilder, UPayloadFormat, UTransport};
use up_transport_zenoh::{UPTransportZenoh, zenoh_config};
use zenoh::Config;
use log;

// Helper function to create a Zenoh configuration
fn get_zenoh_config() -> zenoh_config::Config {
    // Use peer mode but disable multicast scouting to prevent connection errors
    // This allows the node to operate standalone without trying to discover other peers
    let zenoh_string = r#"{
        mode: 'peer',
        scouting: {
            multicast: {
                enabled: true
            }
        }
    }"#;

    Config::from_json5(zenoh_string).expect("Failed to load Zenoh config")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Use RUST_LOG env var, default to "info" if not set
    env_logger::Builder::from_env(
        env_logger::Env::default()
    ).init();

    let args = Args::parse();

    let text = fs::read_to_string(&args.config)?;

    let cfg: SensorUpConfigFile = serde_json5::from_str(&text)?;

    let transport = UPTransportZenoh::builder("hpc")
        .expect("authority not accepted!")
        .with_config(get_zenoh_config())
        .build()
        .await
        .expect("unable to build UPTransportZenoh");

    let mut sensor_uuris: Vec<SensorUUri> = Vec::new();

    println!("Loaded {} sensor(s):", cfg.sensors.len());
    for s in &cfg.sensors {
        sensor_uuris.push(s.into());

        println!(
            "- {} ({})",
            s.role_name,
            serde_json5::to_string(&s.sensor_type)?
        );
    }

    println!("{:?}", sensor_uuris);

    loop {
        for s in &sensor_uuris {
            match s.sensor_type {
                SensorType::LaneInvasion => {
                    println!("lane invasion logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_lane_invasion();
                    log::info!("lane invasion payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for lane invasion");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for lane invasion");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for lane invasion");
                }
                SensorType::Collision => {
                    println!("collision logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_collision();
                    log::info!("collision payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for collision");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for collision");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for collision");
                }
                SensorType::ObstacleDetection => {
                    println!("obstacle detection logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_obstacle_detection();
                    log::info!("obstacle detection payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for obstacle detection");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for obstacle detection");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for obstacle detection");
                }
                SensorType::Image => {
                    println!("image logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_image();
                    log::info!("image payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for image");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for image");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for image");
                }
                SensorType::RadarMeasurement => {
                    println!("radar logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_radar();
                    log::info!("radar payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for radar");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for radar");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for radar");
                }
                SensorType::LidarMeasurement => {
                    println!("lidar logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_lidar();
                    log::info!("lidar payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for lidar");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for lidar");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for lidar");
                }
                SensorType::ImuMeasurement => {
                    println!("imu measurement logic for role {}", s.role_name);
                    let uuri = s.uuri.clone();
                    let payload = stubbed_imu_measurement();
                    log::info!("imu measurement payload:\n{payload:?}");
                    let payload_ser = serde_json::to_vec(&payload)
                        .expect("Unable to serialize payload for imu measurement");
                    let umsg = UMessageBuilder::publish(uuri)
                        .build_with_payload(payload_ser, UPayloadFormat::UPAYLOAD_FORMAT_JSON)
                        .expect("Unable to create publish message for imu measurement");
                    transport
                        .send(umsg)
                        .await
                        .expect("Failed to send message for imu measurement");
                }
            }
        }
        thread::sleep(Duration::from_millis(1000));
    }
}
