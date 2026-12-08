use crate::world::{ID, RawEcs, STATIC_DELTA, Second, model::Position};

pub fn position_update_by_velocity(ecs: &RawEcs, _delta: &Second, id: ID) -> Position {
    let index = ecs.id_to_index(&id).unwrap();
    let pos = ecs.position[index].clone();
    let v = ecs.velocity[index].clone();
    Position(pos.0 + (STATIC_DELTA * v.0), pos.1 + (STATIC_DELTA * v.1))
}
