#![allow(unused_variables)]
#![allow(unused_assignments)]

const TOUCHDOWN_POINTS: i32 = 6;

fn main() {
    let season: &str = "Winter";
    let mut point_scored = 28;
    point_scored = 35;

    let event_time = "06:00";
    let event_time = 6;

    let favorite_beverage = "Red Bull";

    println!(
        "{0} {1} {2} {3}",
        season, point_scored, event_time, TOUCHDOWN_POINTS
    );
}
