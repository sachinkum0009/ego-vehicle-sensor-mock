use carla::road::element::{LaneMarking_Color, LaneMarking_LaneChange, LaneMarking_Type};
use carla_data_serde::{LaneInvasionEventSerDe, LaneMarkingSerDe};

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
