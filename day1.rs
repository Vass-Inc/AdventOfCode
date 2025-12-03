use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;


fn main(){
	part_one();	
}

fn read_lines(filename: impl AsRef<Path>) -> Vec<String>
{
	let file = File::open(filename).expect("no file");
	let buf = BufReader::new(file);

	buf.lines()
	.map(|l| l.expect("Couldn't parse the line"))
	.collect()
}

fn part_one(/*FILENAME*/) {
	let file = read_lines("sample.txt");
	let mut res = 0;
	let mut beg = 50;
	let hints: Vec<i32> = file
		.iter()
		.map(|s| {
			let (dir, val) = s.split_at(1);
			let n: i32 = val.parse().unwrap();
			match dir {
				"R" => n,
				"L" => -n,
				&_ => todo!(),
			}

		})
		.collect();

	for s in &hints {
		beg = (beg + s) % 100;
		if beg == 0 {
			res += 1;
		}
	}
	println!("Result: {:?}", res);
}