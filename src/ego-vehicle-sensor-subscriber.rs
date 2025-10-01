use carla_data_serde::{
    CollisionEventSerDe, ImageEventSerDe, LaneInvasionEventSerDe, LidarMeasurementSerDe,
    ObstacleDetectionEventSerDe, RadarMeasurementSerDe, ImuMeasurementSerDe,
};
use clap::Parser;
use core::pin::Pin;
use ego_vehicle_sensor_mock::{Args, SensorType, SensorUUri, SensorUpConfigFile};
use serde::de::DeserializeOwned;
use std::fs;
use std::marker::PhantomData;
use std::sync::Arc;
use std::thread;
use up_rust::{UListener, UMessage, UTransport};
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

struct SensorListener<T> {
    msg_type: String,
    _marker: PhantomData<fn() -> T>,
}

impl<T> SensorListener<T> {
    pub fn new(msg_type: &str) -> Self {
        Self {
            msg_type: msg_type.to_string(),
            _marker: PhantomData,
        }
    }
}

impl<T> UListener for SensorListener<T>
where
    T: std::fmt::Debug + DeserializeOwned + Send + 'static, // 'static implied by DeserializeOwned; Send is usually wise
{
    fn on_receive<'life0, 'async_trait>(
        &'life0 self,
        msg: UMessage,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'async_trait>>
    where
        Self: 'async_trait,
        'life0: 'async_trait,
    {
        Box::pin(async move {
            let Some(bytes) = msg.payload.as_deref() else {
                return;
            };
            if bytes.is_empty() {
                return;
            }

            match serde_json::from_slice::<T>(bytes) {
                Ok(payload) => {
                    // use `payload` here; avoid holding it across any `.await`
                    let p = &payload;
                    println!("Deserialized just fine type: {}", self.msg_type);

                    log::info!("Payload contents for type: {} is \n{:?}", self.msg_type, p);
                }
                Err(err) => {
                    panic!(
                        "Unable to deserialize message of type: {}, with error: {:?}",
                        self.msg_type, err
                    );
                }
            }
        })
    }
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

    let lane_invasion_listener: Arc<dyn UListener> = Arc::new(SensorListener::<
        LaneInvasionEventSerDe,
    >::new("lane invasion"));
    let collision_listener: Arc<dyn UListener> =
        Arc::new(SensorListener::<CollisionEventSerDe>::new("collision"));
    let obstacle_detection_listener: Arc<dyn UListener> = Arc::new(SensorListener::<
        ObstacleDetectionEventSerDe,
    >::new("obstacle detection"));
    let image_listener: Arc<dyn UListener> =
        Arc::new(SensorListener::<ImageEventSerDe>::new("image"));
    let lidar_listener: Arc<dyn UListener> =
        Arc::new(SensorListener::<LidarMeasurementSerDe>::new("lidar"));
    let radar_listener: Arc<dyn UListener> =
        Arc::new(SensorListener::<RadarMeasurementSerDe>::new("radar"));
    let imu_listener: Arc<dyn UListener> =
        Arc::new(SensorListener::<ImuMeasurementSerDe>::new("imu"));

    for s in &sensor_uuris {
        match s.sensor_type {
            SensorType::LaneInvasion => {
                println!("lane invasion logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, lane_invasion_listener.clone())
                    .await
                    .expect("Failed to send message for lane invasion");
            }
            SensorType::Collision => {
                println!("collision logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, collision_listener.clone())
                    .await
                    .expect("Failed to send message for collision");
            }
            SensorType::ObstacleDetection => {
                println!("obstacle detection logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, obstacle_detection_listener.clone())
                    .await
                    .expect("Failed to send message for obstacle detection");
            }
            SensorType::Image => {
                println!("image logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, image_listener.clone())
                    .await
                    .expect("Failed to send message for image");
            }
            SensorType::RadarMeasurement => {
                println!("radar logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, radar_listener.clone())
                    .await
                    .expect("Failed to send message for radar");
            }
            SensorType::LidarMeasurement => {
                println!("lidar logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, lidar_listener.clone())
                    .await
                    .expect("Failed to send message for lidar");
            }
            SensorType::ImuMeasurement => {
                println!("imu measurement logic for role {}", s.role_name);
                let uuri = s.uuri.clone();
                transport
                    .register_listener(&uuri, None, imu_listener.clone())
                    .await
                    .expect("Failed to send message for imu");
            }
        }
    }

    thread::park();

    Ok(())
}
