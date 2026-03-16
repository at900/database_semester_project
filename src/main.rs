use std::fs::{File, OpenOptions};
use std::env;
use std::io::{self, Read, BufRead, Seek, SeekFrom, Write};
use std::os::windows::fs::FileExt;
use std::sync::Arc;

fn main() {
    let mut db = Db::acquire_db();
    loop {
        // string to store user input in
        let mut input_text = String::new();

        // read input
        io::stdin()
            .read_line(&mut input_text)
            .expect("Failed to read input");
        
        // parse command and dispatch
        if let Some(command) = parse_command(input_text) {
            match command {
                Command::Exit => break,
                Command::Get(key) => {
                    let value = db.get(&key);
                    // if value found, print it
                    if let Some(value) = value {
                        println!("{value}");
                    }
                },
                Command::Set(key, value) => {
                    db.set(&key, &value);
                },
            }
        } else {
            println!("Invalid Command");
        }
    }
}

enum Command {
    Exit,
    Get(String),
    Set(String, String),
}

fn parse_command(input: String) -> Option<Command> {
    // split the input on white space characters
    let mut split = input.split_whitespace();
    // in a valid command, the first word should be a valid command: EXIT, GET, or SET
    // if the command doesnt fit the expected structure, the ? operators or the else block will return the function with a None
    let command = split.next()?;
    if command == "EXIT" {
        return Some(Command::Exit);
    } else if command == "GET" {
        // the GET command takes 1 argument which is be the second word in a valid input
        let key = split.next()?;
        return Some(Command::Get(key.to_string()));
    } else if command == "SET" {
        // the SET command takes 2 arguments which are be the second and third words in a valid input
        let key = split.next()?;
        let value = split.next()?;
        return Some(Command::Set(key.to_string(), value.to_string()));
    } else {
        return None;
    }
}

// take in a line of text from the data.db file, and output the key and the value
fn parse_line(line: String) -> Option<(String, String)> {
    let mut split = line.split_whitespace();
    let key = split.next()?;
    let value = split.next()?; 
    Some((key.to_string(), value.to_string()))
}

struct Db {
    handle: Arc<File>,
    index: (Vec<(String, usize)>, usize),
}

impl Db {
    fn acquire_db() -> Self {
        let handle = OpenOptions::new()
                .write(true)
                .read(true)
                .append(true)
                .create(true)
                .open("data.db").expect("ERROR: encountered unexpected error creating or opening data.db");
        let handle = Arc::new(handle);
        let mut db = Self {
            handle,
            index: (Vec::new(), 0),
        };
        db.build_index();
        db
    }

    // take in a key and return the index of its entry in the index
    fn search_index(&mut self, key: &str) -> Option<usize> {
        let mut i = 0;
        for (key_in_index, line_number) in self.index.0.iter() {
            if key == key_in_index {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    fn build_index(&mut self) {
        // create a buffered reader to read the file efficiently line by line
        let mut reader = io::BufReader::new(self.handle.clone());
        
        let mut line_number = 0;
        // iterate over the lines in the file
        for line in reader.lines() {
            let line: String = line.unwrap();
            if let Some((key, value)) = parse_line(line) {
                if let Some(i) = self.search_index(&key) {
                    // overwrite old index entry
                    self.index.0[i] = (key, line_number);
                } else {
                    // add to index
                    self.index.0.push((key, line_number));
                }
            }
            line_number += 1;
        }
        self.index.1 = line_number - 1;
    }

    fn get(&mut self, key: &str) -> Option<String> {
        if let Some(i) = self.search_index(key) {
            let mut reader = io::BufReader::new(self.handle.clone());
            reader.seek(SeekFrom::Start((0))).ok()?;
            let adr = self.index.0[i].1;
            let mut line_number = 0;
            // iterate over the lines in the file
            for line in reader.lines() {
                if line_number == adr {
                    let line = line.ok()?;
                    if let Some((_, value)) = parse_line(line) {
                        return Some(value);
                    } else {
                        return None;
                    }
                }
                line_number += 1;
            }
            None
        } else {
            None
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        // write the data to the file
        let data = format!("{key} {value}\n");
        self.handle.write_all(&data.as_bytes()).expect("ERROR: couldn't write to the db successfully");
        // iterate the line counter of the index
        self.index.1 += 1;

        if let Some(i) = self.search_index(key) {
            // if the key already has an entry in the index, update the line number the index points to.
            self.index.0[i] = (key.to_string(), self.index.1);
        } else {
            // create a new index entry
            self.index.0.push((key.to_string(), self.index.1));
        }
    }
}