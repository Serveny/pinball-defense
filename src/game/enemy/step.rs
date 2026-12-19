use crate::generated::world_1::road_points::{ROAD_DISTS, ROAD_POINTS};
use crate::prelude::*;

#[derive(Reflect)]
pub(super) struct Step {
    i_road_point: usize,
    pub direction: Vec3,
    distance_to_walk: f32,
    distance_walked: f32,
}

impl Step {
    pub fn new(i: usize) -> Self {
        let start = i.saturating_sub(1);
        let direction = ROAD_POINTS
            .get(i)
            .zip(ROAD_POINTS.get(start))
            .map_or(Vec3::ZERO, |(to, from)| (*to - *from).normalize_or_zero());
        Self {
            i_road_point: i,
            distance_to_walk: ROAD_DISTS.get(start).copied().unwrap_or_default(),
            distance_walked: 0.,
            direction,
        }
    }

    pub fn walk(&mut self, current_pos: Vec3, distance: f32) -> Option<Vec3> {
        self.distance_walked += distance;
        if self.distance_walked < self.distance_to_walk {
            return Some(current_pos + self.direction * distance);
        }
        let point = self.i_road_point;
        if point >= ROAD_POINTS.len() - 1 {
            return None;
        }
        *self = Self::new(point + 1);
        ROAD_POINTS.get(point).copied()
    }
}
