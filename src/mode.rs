use std::io::stdin;

pub fn AppendMode(lineBuff: &mut Vec<String>, usrcmmd: &str) -> usize {
    let usrCmdTrimmed = usrcmmd.trim();
    let stdin = stdin();
    let mut usrBuff: String = String::with_capacity(40);
    let mut bytesWrote: usize = 0;
    if usrCmdTrimmed.len() == 1 {
        loop {
            usrBuff.clear();
            let bytes = stdin.read_line(&mut usrBuff).unwrap();
            if usrBuff == ".\n" {
                break;
            }
            bytesWrote += bytes;
            lineBuff.push(usrBuff.clone());
        }
    } else if usrCmdTrimmed.len() > 1 {
        let charVec: Vec<char> = usrCmdTrimmed.chars().collect();
        if !charVec[charVec.len() - 2].is_numeric() {
            //always uses char right next to a
            println!("?");
            return 0;
        }
        let appendIndexU32: u32 = charVec[charVec.len() - 1].to_digit(10).unwrap();
        let mut appendIndex: usize = appendIndexU32.try_into().unwrap();
        loop {
            usrBuff.clear();
            let bytes = stdin.read_line(&mut usrBuff).unwrap();
            if usrBuff == ".\n" {
                break;
            }
            lineBuff.insert((appendIndex - 1), usrBuff.clone());
            appendIndex += 1;
            bytesWrote += bytes;
        }
    }
    return bytesWrote;
}

pub fn PrintBuf(strBuf: &Vec<String>) {
    let concatedBuff = strBuf.concat();
    print!("{}", concatedBuff);
}
