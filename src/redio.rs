use std::{
    fs::File,
    io::{BufRead, BufReader, Error, Read},
};

pub fn readFiledata(fileName: &str, strBuf: &mut Vec<String>) -> Result<usize, Error> {
    let file_to_read: File;
    match File::open(fileName) {
        Ok(f) => file_to_read = f,
        Err(error) => return Err(error),
    }
    let mut reader = BufReader::new(file_to_read);
    let mut line: String = String::with_capacity(40);
    let mut total_bytes_read: usize = 0;
    loop {
        let bytes_read = reader.read_line(&mut line).unwrap();
        strBuf.push(line.clone());
        line.clear();
        if bytes_read == 0 {
            break;
        }
        total_bytes_read += bytes_read;
    }
    Ok(total_bytes_read) //return 
}
