mod day01;

fn main() {
    let res = day01::day01_b("data/day01.txt");
    if let Ok(v) = res {
        println!("Result: {v}");
    }
}
