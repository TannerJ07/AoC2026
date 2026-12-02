use std::io::Read;

fn main() {
    let mut input: String = String::new();
    std::fs::File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();
    let mut colors = "roygbv".chars().cycle().enumerate().skip(1);
    let mut input: Vec<_> = input.trim().chars().collect();
    for c in input.iter() {
        let k: Vec<_> = colors.by_ref().take_while(|(_, p)| p != c).collect();
    }
    println!("{}", colors.next().unwrap().0 - 1);
    let mut colors = "roygbv".chars().cycle().enumerate().skip(1);
    let order: Vec<_> = "rvbgyo".chars().collect();
    input.sort_by_key(|c| order.iter().position(|o| o == c));
    for c in input {
        let k: Vec<_> = colors.by_ref().take_while(|(_, p)| *p != c).collect();
    }
    println!("{}", colors.next().unwrap().0 - 1);
}
