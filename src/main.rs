use std::fs::{File, OpenOptions};
use std::env;
use std::io;

fn main() {
    // for argument in env::args() {
    //     println!("{argument}");
    // }
    let db = Db::acquire_db();
    loop {
        let mut input_text = String::new();

        io::stdin()
            .read_line(&mut input_text)
            .expect("Failed to read line");
        
        if let Some(command) = parse_command(input_text) {
            match command {
                Command::Exit => break,
                Command::Get(key) => println!("key: {:?}", key),
                Command::Set(key, value) => println!("key: {:?}, value: {:?}", key, value),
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
    let mut split = input.split_whitespace();
    let command = split.next()?;
    if command == "EXIT" {
        return Some(Command::Exit);
    } else if command == "GET" {
        let key = split.next()?;
        println!("{key}");
        return Some(Command::Get(key.to_string()));
    } else if command == "SET" {
        let key = split.next()?;
        let value = split.next()?;
        println!("{key} {value}");
        return Some(Command::Set(key.to_string(), value.to_string()));
    } else {
        return None;
    }
}

struct Db {
    handle: File,
}

impl Db {
    fn acquire_db() -> Self {
        Self {
            handle: OpenOptions::new()
                .write(true)
                .read(true)
                .create(true)
                .open("data.db").unwrap(),
        }
    }

    fn build_index(&mut self) {
        !unimplemented!()
    }

    fn get(&mut self) {
        !unimplemented!()
    }

    fn set(&mut self) {
        !unimplemented!()
    }
}