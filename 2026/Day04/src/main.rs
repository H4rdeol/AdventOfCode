use std::{ fs::read_to_string };
use itertools::Itertools;

fn find_size(barcode: &str) -> usize {
	for i in 0..barcode.len() - 1 {
		let mut parts: Vec<&str> = Vec::new();

		for j in (0..barcode.len()).step_by(i + 1) {
			if j+i+1 >= barcode.len() {
				parts.push(&barcode[j..barcode.len()]);
			} else {
				parts.push(&barcode[j..j+i+1]);
			}
		}

		let mut nb = parts.len();

		for (idx, p) in parts.iter().enumerate() {
			let others: Vec<&str> = [&parts[..idx], &parts[idx+1..]].concat();

			if others.iter().all(|p2| p.chars().zip(p2.chars()).all(|(c, k)| c == k || k == '?' || c == '?')) {
				nb -= 1;
			} else {
				break;
			}

		}

		if nb == 0 {
			return i + 1;
		}
	}
	
	barcode.len()
}

fn first_part(file_content: &str) {

	let mut sol = 0;

	for barcode in file_content.lines() {
		sol += find_size(barcode);
	}

	println!("First part result: {}", sol);
}

fn second_part(file_content: &str) {
	let barcode: String = file_content.lines()
		.join("\n")
		.chars()
		.filter(|c| *c != '\n')
		.collect();

	println!("Second part result: {}", find_size(&barcode));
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

	first_part(&file_content);
	second_part(&file_content);
}
