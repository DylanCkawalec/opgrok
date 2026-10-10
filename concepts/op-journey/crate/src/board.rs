//! Rule 7: the board is a pure projection. Order and placement derive only from lanes + time;
//! `layout_hint` is ignored, and input order of `shots` does not matter.
use crate::model::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub shot_id: String,
    pub lane_id: String,
    /// Row index = rank of lane by (order, id).
    pub row: usize,
    pub t_start_ms: u64,
    pub t_end_ms: u64,
    /// Rank within its lane (left to right).
    pub col: usize,
}

/// Shots of one lane in time order (ties by id).
pub fn lane_shots<'a>(b: &'a Storyboard, lane_id: &str) -> Vec<&'a Shot> {
    let mut v: Vec<&Shot> = b.shots.iter().filter(|s| s.lane_id == lane_id).collect();
    v.sort_by(|a, b| (a.t_start_ms, &a.id).cmp(&(b.t_start_ms, &b.id)));
    v
}

/// Render order: by time, then lane row, then id. Pure and total.
pub fn project(b: &Storyboard) -> Vec<Placed> {
    let mut lanes: Vec<&Lane> = b.lanes.iter().collect();
    lanes.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
    let mut out = vec![];
    for (row, lane) in lanes.iter().enumerate() {
        for (col, s) in lane_shots(b, &lane.id).into_iter().enumerate() {
            let dur = s.spec.as_ref().map(|p| p.duration_ms as u64).unwrap_or(0);
            out.push(Placed {
                shot_id: s.id.clone(),
                lane_id: lane.id.clone(),
                row,
                t_start_ms: s.t_start_ms,
                t_end_ms: s.t_start_ms + dur,
                col,
            });
        }
    }
    out.sort_by(|a, b| (a.t_start_ms, a.row, &a.shot_id).cmp(&(b.t_start_ms, b.row, &b.shot_id)));
    out
}
