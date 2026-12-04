use std::{fs::File, io::Read};

fn main() {
    let mut input = String::new();
    File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();
    let codes: Vec<_> = input.lines().collect();
    let mut cost = 0;
    for code in codes {
        let scans: Vec<_> = code.chars().collect();
        for length in 1..=scans.len() {
            let mut test = scans[0..length].to_vec();
            let mut flag = true;
            for chunk in scans.chunks(length) {
                if !test
                    .iter()
                    .zip(chunk)
                    .all(|(&t, &c)| t == '?' || c == '?' || t == c)
                {
                    flag = false;
                    break;
                }
                for i in 0..test.len() {
                    if test[i] == '?' {
                        test[i] = *chunk.get(i).unwrap_or(&'?');
                    }
                }
            }
            if flag {
                cost += length;
                break;
            }
        }
    }
    println!("{cost}");
    let mut cost = 0;
    let scans: Vec<_> = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    for length in 1..=scans.len() {
        let mut test = scans[0..length].to_vec();
        let mut flag = true;
        for chunk in scans.chunks(length) {
            if !test
                .iter()
                .zip(chunk)
                .all(|(&t, &c)| t == '?' || c == '?' || t == c)
            {
                flag = false;
                break;
            }
            for i in 0..test.len() {
                if test[i] == '?' {
                    test[i] = *chunk.get(i).unwrap_or(&'?');
                }
            }
        }
        if flag {
            cost += length;
            break;
        }
    }
    println!("{cost}");
}
