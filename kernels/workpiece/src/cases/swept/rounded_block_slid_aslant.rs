//! The solid a rounded block fills as it slides along a straight line without turning.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // Every edge of the box rounded to radius 1, every corner to a ball.
    let square = block(s, [0.0; 3], [10.0, 6.0, 4.0])?;
    let edges: Vec<usize> = (0..square.edges.len()).collect();
    let rounded = blended(&square, &edges, &round(1.0), true)?;
    pushed(&rounded, Point3::new(8.0, 5.0, 3.0), "swept")
}
