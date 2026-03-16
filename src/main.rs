use std::fs::{File, OpenOptions};
use std::env;
use std::io::{self, Read, BufRead, Seek, SeekFrom, Write};
use std::os::windows::fs::FileExt;
use std::sync::Arc;

fn main() {
    // for argument in env::args() {
    //     println!("{argument}");
    // }
    let mut db = Db::acquire_db();
    loop {
        let mut input_text = String::new();

        io::stdin()
            .read_line(&mut input_text)
            .expect("Failed to read input");
        
        if let Some(command) = parse_command(input_text) {
            match command {
                Command::Exit => break,
                Command::Get(key) => {
                    let value = db.get(&key);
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
                // .append(true)
                .create(true)
                .open("data.db").expect("encountered unexpected error creating or opening data.db");
        let handle = Arc::new(handle);
        let mut db = Self {
            handle,
            index: (Vec::new(), 0), //todo: build index on start from log file
            // line_counter: 0,
        };
        db.build_index();
        // println!("{:?}", db.index);
        db
    }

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
            // println!("READING LINE {line_number}");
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
        // println!("{:?}", self.index);
    }

    fn get(&mut self, key: &str) -> Option<String> {
        if let Some(i) = self.search_index(key) {
            // println!("i: {i}");
            let mut reader = io::BufReader::new(self.handle.clone());
            reader.seek(SeekFrom::Start((0)));
            let adr = self.index.0[i].1;
            // println!("adr: {adr}");
            let mut line_number = 0;
            // iterate over the lines in the file
            for line in reader.lines() {
                // println!("READING LINE {line_number}");
                if line_number == adr {
                    // println!("FOUND IT");
                    let line = line.unwrap();
                    // println!("{line}");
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


        // for (key_in_index, start, end) in self.index.iter() {
        //     if key == key_in_index {
        //         let mut buf = vec![0; (end-start) as usize];
        //         // read value from offset db_address
        //         self.handle.seek(SeekFrom::Start(*start)).unwrap();
        //         let line = self.handle.seek_read(&mut buf, *start).unwrap();
        //         let read_text = str::from_utf8(&buf).unwrap();
        //         let mut split = read_text.split_whitespace();
        //         let key: &str = split.next().unwrap();
        //         let value = split.next().unwrap();
        //         println!("{value}");
        //     }
        // }
        // None

    }

    fn set(&mut self, key: &str, value: &str) {

        // let offset_before = self.handle.stream_position().unwrap(); // Or file.seek(SeekFrom::Current(0))?

        // // write the data
        let data = format!("{key} {value}\n");
        self.handle.write_all(&data.as_bytes()).expect("");
        self.index.1 += 1;
        // self.handle.write_all(data.as_bytes()).unwrap();

        // let offset_after = self.handle.stream_position().unwrap(); // Or file.seek(SeekFrom::Current(0))?
        if let Some(i) = self.search_index(key) {
            self.index.0[i] = (key.to_string(), self.index.1);
        } else {
            self.index.0.push((key.to_string(), self.index.1));
        }
        // println!("{:?}", self.index);

        // self.index.push((key.to_string(), self.line_counter));
        // writeln!(self.handle, "{key} {value}").unwrap();
        // self.line_counter += 1;
    }
}