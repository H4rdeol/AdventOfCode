use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

fn bfs_get_distance(graph: &HashMap<u32, HashSet<u32>>, goal: u32, start: u32) -> u32 {
    let mut found: VecDeque<u32> = VecDeque::from([start]);
    let mut already_seen: HashSet<u32> = HashSet::from([start]);

    let mut dist = 1u32;

    while !found.is_empty() {
        for _ in 0..found.len() {
            let curr = found.pop_front().unwrap();

            for neighbor in graph.get(&curr).unwrap() {
                if !already_seen.contains(neighbor) {
                    already_seen.insert(*neighbor);
                    found.push_back(*neighbor);
                }
            }
        }

        if already_seen.contains(&goal) {
            break;
        }

        dist += 1;
    }
    dist
}

fn get_perimeter(u_center: i32, v_center: i32, d: u32) -> HashSet<(i32, i32)> {
    let mut points = HashSet::new();
    let (u_min, u_max) = (u_center - d as i32, u_center + d as i32);
    let (v_min, v_max) = (v_center - d as i32, v_center + d as i32);

    for u in u_min..=u_max {
        points.insert((u, v_min));
        points.insert((u, v_max));
    }

    for v in v_min..=v_max {
        points.insert((u_min, v));
        points.insert((u_max, v));
    }

    points
}

fn main() -> Result<(), std::io::Error> {
    let args: Vec<_> = std::env::args().collect();
    let file_content = read_to_string(&args[1])?;

    let mut points: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in file_content.lines() {
        let mut t = line.split("-");

        let nb = t.next().unwrap().parse::<u32>().unwrap();

        for connect_to in t.next().unwrap().split(",") {
            let n = connect_to.parse::<u32>().unwrap();

            points.entry(nb).or_insert(HashSet::from([n])).insert(n);
            points.entry(n).or_insert(HashSet::from([nb])).insert(nb);
        }
    }

    let d1 = bfs_get_distance(&points, 2026, 1);
    let d2 = bfs_get_distance(&points, 2026, 2);
    let d3 = bfs_get_distance(&points, 2026, 3);

    while points.len() > 1 {
        let less_4: HashSet<u32> = points
            .iter()
            .filter(|&(_, values)| values.len() != 4)
            .map(|k| *k.0)
            .collect();

        points.iter_mut().for_each(|(_, v)| {
            v.retain(|a| !less_4.contains(a));
        });

        points.retain(|k, _| !less_4.contains(k));
    }

    println!("First part value: {}", points.into_keys().next().unwrap());

    let (u1, v1) = (77i32, 17);
    let (u2, v2) = (88, -30);
    let (u3, v3) = (91, 21);

    let all1 = get_perimeter(u1, v1, d1);
    let all2 = get_perimeter(u2, v2, d2);
    let all3 = get_perimeter(u3, v3, d3);

    let coord: Vec<(i32, i32)> = all1
        .into_iter()
        .filter(|p| all2.contains(p) && all3.contains(p))
        .collect();

    let coord = coord
        .into_iter()
        .filter(|(u, v)| (u + v) % 2 == 0)
        .map(|(u, v)| ((u + v) / 2, (u - v) / 2))
        .collect::<Vec<(i32, i32)>>();

    println!("Second part value is in: {:?}", coord);

    Ok(())
}
