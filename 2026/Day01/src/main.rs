use std::{collections::HashMap, fs::read_to_string};

fn main() {
	let args: Vec<String> = std::env::args().collect();

	let file_content = match read_to_string(&args[1]) {
		Ok(buffer) => buffer,
		Err(e) => {
			eprintln!("Error trying to open/read the file: {e}");
			return;
		}
	};

	let mut occurences: HashMap<u32, u32> = HashMap::new();

	for line in  file_content.lines() {
		if let Ok(nb) = line.parse::<u32>() {
			occurences.entry(nb)
				.and_modify(|oc| *oc += 1 )
				.or_insert(1);
		}
	}

	let mut values: Vec<(u32, u32)> = occurences.drain().collect();
	values.sort_by(|t1, t2| t2.1.cmp(&t1.1));

	let result = values[0].0 * values[1].0 * values[2].0;
	println!("First part result: {}", result);

	let len = values.len();
	let result = values[len - 1].0 * values[len - 2].0 * values[len - 3].0;
	println!("Second part result: {}", result);
}
