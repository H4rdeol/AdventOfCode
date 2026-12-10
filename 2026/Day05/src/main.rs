use std::fs::read_to_string;

fn main() -> Result<(), std::io::Error> {
	let args: Vec<_> = std::env::args().collect();
	let file_content = read_to_string(&args[1])?;

	for op in file_content.split_whitespace() {
		
	}

	Ok(())
}
