use std::{
    collections::{HashSet, VecDeque},
    fs::read_to_string,
};

type Operators = Box<dyn Fn(u32) -> u32>;

fn create_operator(button: &str) -> Operators {
    if button.contains("->") {
        let mut splitted = button.split("->");

        let to_replace: u32 = splitted.next().unwrap().parse().unwrap();
        let replace_by: u32 = splitted.next().unwrap().parse().unwrap();

        return Box::new(move |a| {
            let screen = a
                .to_string()
                .replace(&to_replace.to_string(), &replace_by.to_string());

            screen.parse::<u32>().unwrap()
        });
    }

    if button.as_bytes()[0].is_ascii_digit() {
        let value: u32 = button.parse().unwrap();
        return Box::new(move |a| a * 10 + value);
    }

    let c = button.chars().next().unwrap();
    if ['*', '/'].contains(&c) {
        let b: u32 = button[1..].parse().unwrap();

        return match c {
            '*' => Box::new(move |a| a * b),
            '/' => Box::new(move |a| a / b),
            _ => panic!(),
        };
    }

    match button {
        "oct" => Box::new(|a| format!("{a:o}").parse::<u32>().unwrap()),
        "bksp" => Box::new(|a| a / 10),
        _ => panic!(),
    }
}

fn backtrack_part1(ops: &[Operators]) -> HashSet<u32> {
    let mut found: VecDeque<(u32, u32)> = VecDeque::from([(0, 0)]);
    let mut already_seen: HashSet<u32> = HashSet::from([0]);

    while !found.is_empty() {
        let (curr, nb) = found.pop_front().unwrap();

        if nb >= 3 {
            continue;
        }

        for op in ops {
            let new = op(curr);

            if !already_seen.contains(&new) {
                already_seen.insert(new);
                found.push_back((new, nb + 1));
            }
        }
    }
    already_seen
}

fn backtrack_part2(ops: &[Operators]) -> HashSet<u32> {
    let mut found: VecDeque<u32> = VecDeque::from([0]);
    let mut already_seen: HashSet<u32> = HashSet::from([0]);

    while !found.is_empty() {
        let curr = found.pop_front().unwrap();

        for op in ops {
            let new = op(curr);

            if !already_seen.contains(&new) {
                if new.ilog10() + 1 >= 5 {
                    continue;
                }
                already_seen.insert(new);
                found.push_back(new);
            }
        }
    }
    already_seen
}

fn main() -> Result<(), std::io::Error> {
    let args: Vec<_> = std::env::args().collect();
    let file_content = read_to_string(&args[1])?;

    let mut buttons: Vec<Operators> = Vec::new();

    for op in file_content.split_whitespace() {
        let mut o = op.replace("]", "");

        o.remove(0);
        buttons.push(create_operator(&o));
    }

    let nb = backtrack_part1(&buttons).iter().sum::<u32>();
    let nb2 = backtrack_part2(&buttons).iter().sum::<u32>();

    println!("First part value: {}", nb);
    println!("Second part value: {}", nb2);

    Ok(())
}
