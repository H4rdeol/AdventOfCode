use std::{ collections::{ HashSet }, fs::read_to_string };

const TREE_CHAR: char = '#';

fn first_part(lines: &[&str]) {
	let mut count = 0;

	for (y, line) in lines.iter().enumerate() {
		for (x, char) in line.char_indices() {
			if char != TREE_CHAR {
				continue;
			}

			for (x2, k) in line[x..].char_indices() {
				if k != TREE_CHAR || x2 == 0 {
					continue;
				}

				let size = (x2 + x) - x;

				if y + size >= lines.len() {
					continue;
				}

				if lines[y + size].chars().nth(x).unwrap() == TREE_CHAR &&
					lines[y + size].chars().nth(x2 + x).unwrap() == TREE_CHAR {
					count += 1;
				}
			}
		}
	}

	println!("First part result: {}", count);
}

fn second_part(lines: &[&str]) {
	let mut trees: Vec<(i32, i32)> = Vec::new();

	for (y, line) in lines.iter().enumerate() {
		for (x, c) in line.char_indices() {
			if c == TREE_CHAR {
				trees.push((y as i32, x as i32));
			}
		}
	}

	let tree_set: HashSet<&(i32, i32)> = HashSet::from_iter(trees.iter());
	let mut count = 0;

	for &(y1, x1) in &trees {
		for &(y2, x2) in &trees {
			let dx = x2 - x1;
			let dy = y2 - y1;

			let (y3, x3) = (y2 + dx, x2 - dy);
			let (y4, x4) = (y3 - dy, x3 - dx);
			let (y5, x5) = (y4 - dx, x4 + dy);

			if y1 <= y2 && x1 < x2 && (y1, x1) != (y2, x2) && (y1, x1) == (y5, x5)
				&& tree_set.contains(&(y3, x3)) && tree_set.contains(&(y4, x4)) {
					count += 1;
				}
		}
	}

	println!("Second part result: {}", count);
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

	let lines: Vec<&str> = file_content.lines().collect();

	first_part(&lines);
	second_part(&lines);
}
