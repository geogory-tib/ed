use std::io::{Write, stdin, stdout};

pub fn Append_Mode(line_buff: &mut Vec<String>, usrcmmd: &str) -> usize {
    let user_cmmd_trimmed = usrcmmd.trim();
    let stdin = stdin();
    let mut usr_buff: String = String::with_capacity(40);
    let mut bytes_wrote: usize = 0;
    if user_cmmd_trimmed.len() == 1 {
        // just appends on end
        loop {
            usr_buff.clear();
            let bytes = stdin.read_line(&mut usr_buff).unwrap();
            if usr_buff == ".\n" {
                break;
            }
            bytes_wrote += bytes;
            line_buff.push(usr_buff.clone());
        }
    } else if user_cmmd_trimmed.len() > 1 {
        let charVec: Vec<char> = user_cmmd_trimmed.chars().collect();
        if !charVec[charVec.len() - 2].is_numeric() {
            //always uses char right next to a
            println!("?");
            return 0;
        }
        let append_indexU32: u32 = charVec[charVec.len() - 2].to_digit(10).unwrap_or_else(|| {
            println!("?");
            return 0;
        });
        let mut append_index: usize = append_indexU32.try_into().unwrap(); //panics if interger
        //overflow
        if append_index > line_buff.len() {
            println!("?");
            return 0;
        }
        loop {
            usr_buff.clear();
            let bytes = stdin.read_line(&mut usr_buff).unwrap();
            if usr_buff == ".\n" {
                break;
            }
            line_buff.insert(append_index, usr_buff.clone());
            append_index += 1;
            bytes_wrote += bytes;
        }
    }
    return bytes_wrote;
}

pub fn Print_Mode(str_buf: &[String], userCmd: &str) -> usize {
    let user_cmd_trimmed = userCmd.trim();
    if user_cmd_trimmed == "p" {
        let end_of_line = str_buf.len() - 1;
        let end_string = &str_buf[end_of_line - 1];
        print!("{}", end_string);
        return str_buf.len();
    } else if user_cmd_trimmed == ",p" {
        for Str in str_buf.iter() {
            print!("{}", Str);
        }
        return str_buf.len();
    } else {
        let mut user_cmd_trimmed = user_cmd_trimmed.replace("p", "");
        let nums_split: Vec<&str> = user_cmd_trimmed.split(',').collect();
        let start_index: u32 = nums_split[0].parse().unwrap_or_else(|_| {
            println!("?");
            return 0;
        });
        let mut start_index: usize = start_index.try_into().unwrap();
        let end_index: u32 = nums_split[1].parse().unwrap_or_else(|_| {
            println!("?");
            return 0;
        });
        let end_index: usize = end_index.try_into().unwrap();
        while start_index < end_index {
            print!("{}", &str_buf[start_index]);
            start_index += 1;
        }
        return 0;
    }
}
