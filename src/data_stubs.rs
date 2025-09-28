use carla::geom::Location as CarlaLocation;
use carla::road::element::{LaneMarking_Color, LaneMarking_LaneChange, LaneMarking_Type};
use carla::sensor::data::{
    Color, LidarDetection as CarlaLidarDetection, RadarDetection as CarlaRadarDetection,
};
use carla_data_serde::{
    ActorSerDe, CollisionEventSerDe, ImageEventSerBorrowed, LaneInvasionEventSerDe,
    LaneMarkingSerDe, LidarMeasurementSerBorrowed, ObstacleDetectionEventSerDe,
    RadarMeasurementSerBorrowed, Vector3DSerDe, ImuMeasurementSerDe,
};
use nalgebra::{Isometry3, Translation3};

pub fn stubbed_lane_invasion() -> LaneInvasionEventSerDe {
    let lane_marking = LaneMarkingSerDe {
        marking_type: LaneMarking_Type::Solid,
        marking_color: LaneMarking_Color::Yellow,
        lane_change: LaneMarking_LaneChange::None,
        width: 1.2,
    };

    LaneInvasionEventSerDe {
        crossed_lane_markings: vec![lane_marking],
    }
}

pub fn stubbed_host_actor() -> ActorSerDe {
    ActorSerDe {
        id: 0,
        type_id: "host".to_string(),
        display_id: "ego vehicle".to_string(),
        location: Translation3::new(1.0, 2.0, 0.0),
        transform: Isometry3::translation(40.0, 30.0, 3.0),
        velocity: Vector3DSerDe {
            x: 4.0,
            y: 5.0,
            z: 0.1,
        },
        acceleration: Vector3DSerDe {
            x: 0.5,
            y: 0.2,
            z: 0.0,
        },
    }
}

pub fn stubbed_other_actor() -> ActorSerDe {
    ActorSerDe {
        id: 1,
        type_id: "actor".to_string(),
        display_id: "actor vehicle".to_string(),
        location: Translation3::new(2.0, 4.0, 0.0),
        transform: Isometry3::translation(20.0, 15.0, 2.0),
        velocity: Vector3DSerDe {
            x: 3.0,
            y: 6.0,
            z: 0.2,
        },
        acceleration: Vector3DSerDe {
            x: 0.7,
            y: 0.3,
            z: 0.0,
        },
    }
}

pub fn stubbed_collision() -> CollisionEventSerDe {
    let actor = stubbed_host_actor();
    let other_actor = stubbed_other_actor();
    let normal_impulse = Vector3DSerDe {
        x: 2.0,
        y: 1.7,
        z: 0.0,
    };

    CollisionEventSerDe {
        actor,
        other_actor: Some(other_actor),
        normal_impulse,
    }
}

pub fn stubbed_obstacle_detection() -> ObstacleDetectionEventSerDe {
    let actor = stubbed_host_actor();
    let other_actor = stubbed_other_actor();

    ObstacleDetectionEventSerDe {
        actor,
        other_actor,
        distance: 40.0,
    }
}

pub fn stubbed_image() -> ImageEventSerBorrowed<'static> {
    const H: usize = 2;
    const W: usize = 3;

    // A tiny 2x3 RGBA test pattern stored in static memory.
    // Using a 'static backing store lets us safely return an ArrayView2<'static, _>.
    static PIXELS: [Color; H * W] = [
        Color {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        }, // red
        Color {
            r: 0,
            g: 255,
            b: 0,
            a: 255,
        }, // green
        Color {
            r: 0,
            g: 0,
            b: 255,
            a: 255,
        }, // blue
        Color {
            r: 255,
            g: 255,
            b: 0,
            a: 255,
        }, // yellow
        Color {
            r: 0,
            g: 255,
            b: 255,
            a: 255,
        }, // cyan
        Color {
            r: 255,
            g: 0,
            b: 255,
            a: 255,
        }, // magenta
    ];

    let view = ndarray::ArrayView2::from_shape((H, W), &PIXELS)
        .expect("static PIXELS should match (H, W) shape");

    ImageEventSerBorrowed {
        height: H,
        width: W,
        len: PIXELS.len(),
        is_empty: PIXELS.is_empty(),
        fov_angle: 90.0,
        array: view,
    }
}

pub fn stubbed_lidar() -> LidarMeasurementSerBorrowed<'static> {
    // A tiny static set of detections so we can return a &'static [..]
    static DETECTIONS: [CarlaLidarDetection; 5] = [
        CarlaLidarDetection {
            point: CarlaLocation {
                x: 1.0,
                y: 0.0,
                z: 0.5,
            },
            intensity: 0.2,
        },
        CarlaLidarDetection {
            point: CarlaLocation {
                x: 1.5,
                y: 0.2,
                z: 0.45,
            },
            intensity: 0.5,
        },
        CarlaLidarDetection {
            point: CarlaLocation {
                x: 2.0,
                y: -0.3,
                z: 0.55,
            },
            intensity: 0.8,
        },
        CarlaLidarDetection {
            point: CarlaLocation {
                x: 0.5,
                y: 1.0,
                z: 0.6,
            },
            intensity: 0.3,
        },
        CarlaLidarDetection {
            point: CarlaLocation {
                x: -0.2,
                y: -0.6,
                z: 0.4,
            },
            intensity: 0.9,
        },
    ];

    LidarMeasurementSerBorrowed {
        horizontal_angle: 0.0, // stubbed sweep angle (radians)
        channel_count: 2,      // stubbed channel count
        len: DETECTIONS.len(),
        is_empty: DETECTIONS.is_empty(),
        detections: &DETECTIONS,
    }
}

pub fn stubbed_radar() -> RadarMeasurementSerBorrowed<'static> {
    // Small static set so we can return a &'static [..]
    static DETECTIONS: [CarlaRadarDetection; 4] = [
        CarlaRadarDetection {
            velocity: 12.5,
            azimuth: 0.05,
            altitude: -0.01,
            depth: 25.0,
        },
        CarlaRadarDetection {
            velocity: -3.2,
            azimuth: -0.10,
            altitude: 0.00,
            depth: 32.7,
        },
        CarlaRadarDetection {
            velocity: 5.8,
            azimuth: 0.30,
            altitude: 0.02,
            depth: 18.4,
        },
        CarlaRadarDetection {
            velocity: 0.0,
            azimuth: 0.00,
            altitude: 0.00,
            depth: 10.0,
        },
    ];

    RadarMeasurementSerBorrowed {
        detection_amount: DETECTIONS.len(),
        detections: &DETECTIONS,
        len: DETECTIONS.len(),
        is_empty: DETECTIONS.is_empty(),
    }
}

pub fn stubbed_imu_measurement() -> ImuMeasurementSerDe {
    ImuMeasurementSerDe {
        accelerometer: Vector3DSerDe {
            x: 0.2,
            y: -0.1,
            z: 9.81,
        },
        gyroscope: Vector3DSerDe {
            x: 0.01,
            y: -0.02,
            z: 0.005,
        },
        compass: 1.57, // ~90° if interpreted as radians
    }
}
