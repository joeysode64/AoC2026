use std::{env::args, fs::read_to_string};

pub fn read_input_file() -> String {
    read_to_string(args().nth(1).expect("No input file given")).expect("Failed to open input file")
}
