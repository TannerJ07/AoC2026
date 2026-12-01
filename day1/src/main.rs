use std::io::Read;

fn main() {
    let mut input: String = String::new();
    std::fs::File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();
    let numbers: Vec<u32> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut count: Vec<(u32, u32)> = vec![0; 1000].into_iter().zip(0..).collect();
    for num in numbers {
        count[num as usize].0 += 1;
    }
    count.sort_by_key(|n| n.0);
    println!("{}", count[999].1 * count[998].1 * count[997].1);
    count = count.into_iter().skip_while(|n| n.0 == 0).collect();
    println!("{}", count[0].1 * count[1].1 * count[2].1);
}
