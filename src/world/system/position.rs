use crate::world::{ID, RawEcs, STATIC_DELTA, Second, model::Position};

pub fn position_update_by_velocity(ecs: &RawEcs, _delta: &Second, id: ID) -> Position {
    let pos = ecs.position[id].clone();
    let v = ecs.velocity[id].clone();
    Position(pos.0 + (STATIC_DELTA * v.0), pos.1 + (STATIC_DELTA * v.1))
}
