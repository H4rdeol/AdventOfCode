use std::{ collections::HashSet, fs::read_to_string };
use itertools::Itertools;

fn first_part(file_content: &str) {

	let mut sol = 0;
	let colorspace: HashSet<char> = HashSet::from(['r','o','y','g','b','v']);

	for barcode in file_content.lines() {
		let mut instruction_len = 1;
		let mut matched = false;
		let mut primals: HashSet<String> = HashSet::new();

		while !matched {
			let memo: HashSet<String> = primals
    			.iter()
    			.filter(|prim| instruction_len % prim.len() == 0)
    			.map(|prim| prim.repeat(instruction_len / prim.len()))
    			.collect();

			for perm in (0..instruction_len)
        		.map(|_| colorspace.iter().copied())
        		.multi_cartesian_product() {
					let str_perm = perm.iter().cloned().collect::<String>();
					if !memo.contains(&str_perm) {
						primals.insert(str_perm);
						if barcode.char_indices()
							.all(|(idx, c)| c == '?' || c == perm[idx % instruction_len]) {
								matched = true;
								break;
							}
					}
				}

			if !matched {
				instruction_len += 1;
			}
		}
		sol += instruction_len;
	}

	println!("First part result: {}", sol);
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
}
