use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::error::Error;
use std::net::IpAddr;

fn read_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;

    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}
// more shorter way to read from a file by chaining the methods

//ternary opertator returning an option value
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}

// fn main() -> Result<(), Box<dyn Error>> {
//     let greeting_file = File::open("gretting.txt")?;
    
//     Ok(())
    

    

    
// }
fn main(){
    let hello = "hello";
    let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating the file: {error:?}");
            })
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    });
    let open_some_file = File::open("somfile.txt").unwrap();
    let open_some_file = File::open("somfile.txt").expect("this file should be included");

    let username = read_from_file().expect("Could not read username from file");
    println!("Username: {:?}", username);

    let greeting_file_result = File::open("text.txt");
    let greeting_file = match greeting_file_result {
        //if the file is found, return the file
        Ok(file) => file,
        //if the file is not found, create a new file
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("text.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("problem creating the file : {e}"),
            },
            //if the file is not found, panic the error message
            _ => {
                panic!("problem opening the file {:?}", error);
            }
        },
    };
    //creating a new file
    let create_a_new_file = File::open("file1.rs").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("file1.rs")
                .unwrap_or_else(|error| panic!("problem creating the file {error:?}"))
        } else {
            panic!("error opening the file {error:?}")
        }
    });
    let home: IpAddr = "127.0.0.1".parse().expect( "hardcoded IP address should be valid");
}

