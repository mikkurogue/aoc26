mod day_one;
mod day_two;

fn main() {
    merry_christmas();

    day_one::part_one().unwrap();
    day_one::part_two().unwrap();

    println!("----");

    day_two::part_one().unwrap();
    day_two::part_two().unwrap();

    happy_new_year();
}

fn merry_christmas() {
    const RED: &str = "\x1b[91m";
    const GREEN: &str = "\x1b[92m";
    const GOLD: &str = "\x1b[93m";
    const RESET: &str = "\x1b[0m";

    println!("{GREEN}⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿{RESET} {RED}MERRY CHRISTMAS{RESET} {GREEN}⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿{RESET}");
    println!("{GOLD}              ✨ 🎄 ✨{RESET}");
}

fn happy_new_year() {
    const GOLD: &str = "\x1b[93m";
    const CYAN: &str = "\x1b[96m";
    const PURPLE: &str = "\x1b[95m";
    const RESET: &str = "\x1b[0m";

    println!(
        "{PURPLE}⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿{RESET} {GOLD}AND A HAPPY NEW YEAR{RESET} {PURPLE}⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿{RESET}"
    );
    println!("{CYAN}              ✨ 🎆 ✨{RESET}");
}
