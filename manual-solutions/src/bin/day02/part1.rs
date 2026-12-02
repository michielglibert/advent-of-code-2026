use std::collections::HashMap;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
type Cache = HashMap<(char, char), u32>;

pub fn solve(input: &str) -> u32 {
    let mut distance: u32 = 0;
    let mut cache = Cache::new();
    let mut pointer: usize = 0;

    for char in input.chars() {
        let waypoint_distance =
            get_waypoint_distance(pointer % PATTERN.len(), char, &mut cache).unwrap();
        distance += waypoint_distance;
        pointer += usize::try_from(waypoint_distance).unwrap();
    }

    distance
}

fn get_waypoint_distance(start: usize, waypoint: char, cache: &mut Cache) -> Result<u32, String> {
    let len: usize = PATTERN.len();

    if start >= len {
        return Err("Start is greater than pattern".to_string());
    }

    let current_waypoint = PATTERN[start];

    if waypoint == current_waypoint {
        return Ok(u32::try_from(len).unwrap());
    }

    if let Some(&d) = cache.get(&(current_waypoint, waypoint)) {
        return Ok(d);
    }

    for i in 1..len {
        let pos = (start + i) % len;

        if PATTERN[pos] == waypoint {
            let dist = u32::try_from(i).unwrap();
            cache.insert((current_waypoint, waypoint), dist);
            return Ok(dist);
        }
    }

    //  Should not be reachable
    Ok(0)
}
