use carla::road::element::{LaneMarking_Color, LaneMarking_LaneChange, LaneMarking_Type};
use carla_data_serde::{
    ActorSerDe, CollisionEventSerDe, LaneInvasionEventSerDe, LaneMarkingSerDe,
    ObstacleDetectionEventSerDe, Vector3DSerDe,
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
