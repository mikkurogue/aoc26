use std::{collections::HashMap, error::Error};

/// Im sure this can be done nicer but I also just want to write code bro
pub fn part_one() -> Result<(), Box<dyn Error>> {
    let file_contents = std::fs::read_to_string("inputs/day-one.txt")?;
    let mut freq = HashMap::<i32, usize>::new();

    for line in file_contents.lines() {
        let val = line.parse::<i32>()?;
        *freq.entry(val).or_default() += 1;
    }

    let mut top_three: Vec<_> = freq.into_iter().collect();

    top_three.sort_by(|a, b| b.1.cmp(&a.1));

    let total: i32 = top_three.iter().take(3).map(|(v, _)| v).product();

    println!("total {}", total);
    Ok(())
}

/// im lazy and the solution could be better - just .rev 4head
pub fn part_two() -> Result<(), Box<dyn Error>> {
    let file_contents = std::fs::read_to_string("inputs/day-one.txt")?;
    let mut freq = HashMap::<i32, usize>::new();

    for line in file_contents.lines() {
        let val = line.parse::<i32>()?;
        *freq.entry(val).or_default() += 1;
    }

    let mut top_three: Vec<_> = freq.into_iter().collect();

    top_three.sort_by(|a, b| b.1.cmp(&a.1));

    let total: i32 = top_three.iter().rev().take(3).map(|(v, _)| v).product();

    println!("total {}", total);

    Ok(())
}
