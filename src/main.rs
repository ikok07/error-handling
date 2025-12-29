use std::fs;
use std::io::{stdin, Error};
use std::process::exit;

fn write_to_file() -> Result<String, Error> {
    println!("What file would you like to write to?");
    let mut filename = String::new();
    stdin().read_line(&mut filename)?;

    filename = filename.trim().to_string();

    println!("What would you like to write to the file?");
    let mut content_to_write = String::new();
    stdin().read_line(&mut content_to_write)?;

    content_to_write = content_to_write.trim().to_string();

    fs::write(&filename, content_to_write)?;

    return Ok(filename);
}

fn main() {
    match write_to_file() {
        Ok(filename) => println!("Successfully wrote to file {filename}"),
        Err(err) => {
            eprintln!("There was an error: {err}");
            exit(1);
        }
    }
}