use std::{ collections::{ HashMap, HashSet }, fs::read_to_string };

const PATTERN: &str = "roygbv";

fn part_one(file_content: &str) {
	let mut index: usize = 0;
	let chars: Vec<char> = PATTERN.chars().collect();
	let mut program_counter: HashMap<char, u32> = HashMap::new();

	for c in file_content.chars() {
		program_counter.entry(c)
			.and_modify(|c| *c += 1)
			.or_insert(1);

		if !c.is_alphabetic() {
			break;
		}

		if chars[index % PATTERN.len()] == c {
			index += PATTERN.len();
		}
		while chars[index % PATTERN.len()] != c {
			index += 1;
		}
	}

    println!("First part result: {}", index);
}

fn part_two(file_content: &str)
{
	let mut character_count: HashMap<char, u32> = HashMap::new();
	let mut _used: HashSet<char> = HashSet::new();
	let mut path: [char; PATTERN.len()] = ['r'; PATTERN.len()];

	for c in file_content.chars() {
		if !c.is_alphabetic() {
			break;
		}

		character_count.entry(c)
			.and_modify(|x| *x += 1)
			.or_insert(1);
	}

	let mut idx: usize;
	let mut pattern_rot = PATTERN.to_string();

	for i in 0..character_count.iter().len() {
		path[i] = pattern_rot.chars().nth(0).unwrap();

		idx = PATTERN.len() - 1;
		for j in (0..=idx).rev() {
			if character_count.contains_key(&pattern_rot.chars().nth(j).unwrap()) {
				idx = j;
				break;
			}
		}
		let begin = &pattern_rot[..idx];
		let end = &pattern_rot[idx..];

		pattern_rot = end.to_string() + begin;
	}


	let mut result = 0;
	idx = 0;
	for i in 0..character_count.iter().len() {
		for _ in 0..character_count[&path[i]] {
			if path[i] == PATTERN.chars().nth(idx).unwrap() {
				result += PATTERN.len();
			} else {
				let new = PATTERN.repeat(2)[idx..].find(path[i]).unwrap();

				result += new;
				idx = PATTERN.find(path[i]).unwrap();
			}
		}
	}

    println!("Second part result: {}", result);
}

fn main() {
	let args: Vec<String> = std::env::args().collect();

	let file_content = match read_to_string(&args[1]) {
		Ok(buffer) => buffer,
		Err(e) => {
			eprintln!("Error: {}", e.to_string());
			return;
		}
	};

	part_one(&file_content);
	part_two(&file_content);
}
