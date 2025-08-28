use std::{
    env::args,
    io::{ErrorKind, stdin},
};

use crate::{
    mode::{Append_Mode, Print_Mode},
    redio::readFiledata,
};
mod mode;
mod redio;

fn main() {
    let argv: Vec<String> = args().collect(); // holds all program arguments 
    let mut strBuffer: Vec<String> = Vec::new(); // vector that holds all lines 
    let stdin = stdin(); // refrence to stdin
    let mut usrBuf: String = String::with_capacity(40); // starts with 40 to minimize allocing
    let mut bytes_in_buffer: usize = 0;
    let mut file_exist_or_not: bool = false;
    if argv.len() > 1 {
        let result = readFiledata(&argv[1], &mut strBuffer);
        match result {
            Ok(byte) => {
                bytes_in_buffer = byte;
                file_exist_or_not = true;
            }
            Err(e) => {
                let errorkind = e.kind();
                if errorkind != ErrorKind::NotFound {
                    panic!("Error reading file: {}", errorkind);
                }
            }
        }
    }
    let strBufferlen = strBuffer.len();
    let StartingBufferLen = strBuffer.len();
    loop {
        usrBuf.clear();
        let _ = stdin.read_line(&mut usrBuf);
        if usrBuf.ends_with("a\n") {
            Append_Mode(&mut strBuffer, &mut usrBuf);
        } else if usrBuf.ends_with("p\n") {
            Print_Mode(&strBuffer, &usrBuf);
        } else if usrBuf.ends_with("q\n") {
            if strBufferlen > StartingBufferLen {
                println!("?");
            } else {
                break;
            }
        } else if usrBuf.len() != 0 {
            println!("?")
        }
    }
}
