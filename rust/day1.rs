use std::collections::HashMap;
use std::{fs, io};

fn part1() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    let mut ids: Vec<i64> = Vec::new();

    for line in input.lines() {
        let parsed: Result<Vec<_>, _> = line.split_whitespace().map(str::parse::<i64>).collect();
        let curr_ids: Vec<i64> = parsed.unwrap();
        for id in curr_ids {
            ids.push(id);
        }
    }

    let mut freq: HashMap<i64, i64> = HashMap::new();
    for id in ids {
        match freq.get_mut(&id) {
            Some(value) => {
                *value += 1;
            }
            None => {
                freq.insert(id, 1);
            }
        }
    }

    let mut ordered_ids: Vec<(i64, i64)> = freq.into_iter().collect();
    ordered_ids.sort_by(|(_, freq_a), (_, freq_b)| freq_b.cmp(freq_a));

    assert!(ordered_ids.len() >= 3);
    let mut result: i64 = 1;
    for i in 0..=2 {
        result *= ordered_ids[i].0;
    }
    println!("{result}");
    Ok(())
}

fn part2() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    let mut ids: Vec<i64> = Vec::new();

    for line in input.lines() {
        let parsed: Result<Vec<_>, _> = line.split_whitespace().map(str::parse::<i64>).collect();
        let curr_ids: Vec<i64> = parsed.unwrap();
        for id in curr_ids {
            ids.push(id);
        }
    }

    let mut freq: HashMap<i64, i64> = HashMap::new();
    for id in ids {
        match freq.get_mut(&id) {
            Some(value) => {
                *value += 1;
            }
            None => {
                freq.insert(id, 1);
            }
        }
    }

    let mut ordered_ids: Vec<(i64, i64)> = freq.into_iter().collect();
    ordered_ids.sort_by(|(_, freq_a), (_, freq_b)| freq_b.cmp(freq_a));

    assert!(ordered_ids.len() >= 3);
    let mut result: i64 = 1;
    for (id, _) in ordered_ids.iter().rev().take(3) {
        result *= id;
    }
    println!("{result}");
    Ok(())
}

fn main() -> io::Result<()> {
    let _ = part1();
    let _ = part2();

    Ok(())
}

