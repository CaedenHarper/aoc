use std::collections::{HashSet, VecDeque};

const FILENAME: &str = "inputs/six.txt";

fn parse_line(line: &str) -> Result<(usize, Vec<usize>), Box<dyn std::error::Error>> {
    let Some((source_id, rest)) = line.split_once('-') else {
        return Err("invalid input".into());
    };
    let source_id = source_id.parse::<usize>()? - 1;
    let mut target_ids = Vec::new();
    for target_id in rest.split(',') {
        target_ids.push(target_id.parse::<usize>()? - 1);
    }
    Ok((source_id, target_ids))
}

fn bfs(start: usize, adj: &[Vec<usize>]) -> Vec<i32> {
    const NOT_FOUND: i32 = -1;
    let mut distances = vec![NOT_FOUND; adj.len()];
    let mut queue: VecDeque<usize> = VecDeque::new();

    distances[start] = 0;
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        for &neighbor in &adj[node] {
            if distances[neighbor] == NOT_FOUND {
                distances[neighbor] = distances[node] + 1;
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

pub fn run1() -> Result<u64, Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(FILENAME)?;
    let input = input.trim();

    // Find max id dynamically
    let mut num_ids = 0;
    for line in input.lines() {
        let (source_id, target_ids) = parse_line(line)?;
        num_ids = num_ids.max(source_id);
        if let Some(max_target) = target_ids.iter().max() {
            num_ids = num_ids.max(*max_target);
        }
    }

    let mut adj: Vec<Vec<usize>> = Vec::new();
    for _ in 0..=num_ids {
        adj.push(Vec::new());
    }

    for line in input.lines() {
        let (source_id, target_ids) = parse_line(line)?;
        for target_id in target_ids {
            let source_node = &mut adj[source_id];
            if !source_node.contains(&target_id) {
                source_node.push(target_id);
            }
            let target_node = &mut adj[target_id];
            if !target_node.contains(&source_id) {
                target_node.push(source_id);
            }
        }
    }

    // The main idea is the center is the only node which is equal distance of width - 1 from every corner
    let mut corners: Vec<usize> = Vec::new();
    for (node, adj_list) in adj.iter().enumerate() {
        if adj_list.len() == 2 {
            corners.push(node);
        }
    }

    // Find the width of the square dynamically
    let mut width: i32 = i32::MAX;
    let corner_distances = bfs(corners[0], &adj);
    for &corner in corners.iter().skip(1) {
        let candidate_width = corner_distances[corner] + 1;
        if candidate_width < width {
            width = candidate_width;
        }
    }

    // Init intersection,
    let mut intersection: HashSet<usize> = HashSet::new();
    for (index, &distance) in corner_distances.iter().enumerate() {
        if distance == width - 1 {
            intersection.insert(index);
        }
    }

    // ... then update from each corner
    for &corner in corners.iter().skip(1) {
        let distances = bfs(corner, &adj);
        let mut center_candidates: HashSet<usize> = HashSet::new();
        for (index, &distance) in distances.iter().enumerate() {
            if distance == width - 1 {
                center_candidates.insert(index);
            }
        }
        intersection.retain(|node| center_candidates.contains(node));
    }

    Ok(*intersection.iter().next().ok_or("intersection is empty")? as u64 + 1)
}

pub fn run2() -> Result<u64, Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(FILENAME)?;
    let input = input.trim();

    // Find max id dynamically
    let mut num_ids = 0;
    for line in input.lines() {
        let (source_id, target_ids) = parse_line(line)?;
        num_ids = num_ids.max(source_id);
        if let Some(max_target) = target_ids.iter().max() {
            num_ids = num_ids.max(*max_target);
        }
    }

    let mut adj: Vec<Vec<usize>> = Vec::new();
    for _ in 0..=num_ids {
        adj.push(Vec::new());
    }

    for line in input.lines() {
        let (source_id, target_ids) = parse_line(line)?;
        for target_id in target_ids {
            let source_node = &mut adj[source_id];
            if !source_node.contains(&target_id) {
                source_node.push(target_id);
            }
            let target_node = &mut adj[target_id];
            if !target_node.contains(&source_id) {
                target_node.push(source_id);
            }
        }
    }

    let distance_from_one = bfs(0, &adj);
    let distance_from_two = bfs(1, &adj);
    let distance_from_three = bfs(2, &adj);

    let no_pos = i32::MIN;
    let mut positions: Vec<HashSet<(i32, i32)>> = vec![HashSet::new(); adj.len()];
    // 47,30
    let y_one = 47;
    let x_one = 30;
    // 29,59
    let y_two = 29;
    let x_two = 59;
    // 56,35
    let y_three = 56;
    let x_three = 35;

    // Each node u has unique y, x such that:
    // |y - y_one| + |x - x_one| = d_one(u) for _one, _two, _three
    // However, for reasons I do not fully understand, there are multiple possibilities here which must be narrowed down
    for (node, _) in adj.iter().enumerate().skip(3) {
        for y in 0..100i32 {
            for x in 0..100i32 {
                let eq_one = (y - y_one).abs() + (x - x_one).abs() == distance_from_one[node];
                let eq_two = (y - y_two).abs() + (x - x_two).abs() == distance_from_two[node];
                let eq_three =
                    (y - y_three).abs() + (x - x_three).abs() == distance_from_three[node];
                if eq_one && eq_two && eq_three {
                    positions[node].insert((y, x));
                    // println!("Found {y},{x} for node {}", node + 1);
                    // break 'done;
                }
            }
        }
    }

    // Find only possible options based on neighbors
    for &neighbor in &adj[2025] {
        let mut possible: HashSet<(i32, i32)> = HashSet::new();
        for (x, y) in positions[neighbor].clone() {
            possible.insert((x - 1, y));
            possible.insert((x + 1, y));
            possible.insert((x, y - 1));
            possible.insert((x, y + 1));
        }
        // println!("what?\n{:?}\n{:?}", positions[2025], possible);
        positions[2025].retain(|pos| possible.contains(pos));
    }
    // println!();

    // println!("{:?} of len {}", positions[2025], positions[2025].len());
    Ok(0)
}
