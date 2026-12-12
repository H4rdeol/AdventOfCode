use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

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

    Ok(())
}
