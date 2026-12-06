use std::error::Error;

#[derive(Debug)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for WaypointColor {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err("Unsupported color"),
        }
    }
}

impl From<&WaypointColor> for usize {
    fn from(color: &WaypointColor) -> Self {
        match color {
            WaypointColor::Red => 0,
            WaypointColor::Orange => 1,
            WaypointColor::Yellow => 2,
            WaypointColor::Green => 3,
            WaypointColor::Blue => 4,
            WaypointColor::Violet => 5,
        }
    }
}

const CYCLE_MAX: usize = 6;

pub fn part_one() -> Result<(), Box<dyn Error>> {
    let file_contents = std::fs::read_to_string("inputs/day-two.txt")?;

    let total = file_contents
        .trim()
        .chars()
        .filter_map(|ch| match ch {
            'r' => Some(0),
            'o' => Some(1),
            'y' => Some(2),
            'g' => Some(3),
            'b' => Some(4),
            'v' => Some(5),
            _ => unreachable!("We should not be here, current: {}", ch),
        })
        .fold(0, |acc, target| {
            let here = acc % 6;

            if target > here {
                acc + target - here
            } else {
                acc + target - here + 6
            }
        });

    println!("total distance: {total}");

    Ok(())
}

pub fn part_two() -> Result<(), Box<dyn Error>> {
    let file_contents = std::fs::read_to_string("inputs/day-two.txt")?;

    let mut remaining = [0usize; CYCLE_MAX];

    for c in file_contents.trim().chars() {
        let color = WaypointColor::try_from(c)?;
        let index = usize::from(&color);

        remaining[index] += 1;
    }

    let mut curr = 0; // same as ealrlier current is red, so distance is 0
    let mut total = 0;

    while let Some((target, distance)) = find_instruction(curr, &remaining) {
        remaining[target] -= 1;
        curr = target;
        total += distance;
    }

    println!("total distance {}", total);

    Ok(())
}

fn find_instruction(curr: usize, remaining: &[usize; 6]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;

    for (target, count) in remaining.iter().enumerate() {
        if *count == 0 {
            continue;
        }

        let dis = (target + CYCLE_MAX - curr) % CYCLE_MAX;
        let dis = if dis == 0 { CYCLE_MAX } else { dis };

        if best.is_none_or(|(_, best_dis)| dis > best_dis) {
            best = Some((target, dis));
        }
    }

    best
}
