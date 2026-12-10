use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process;

fn main() {
    let input = match read_input() {
        Ok(input) => input,
        Err(error) => {
            eprintln!("Eingabe konnte nicht gelesen werden: {error}");
            process::exit(1);
        }
    };

    let numbers = match parse_numbers(&input) {
        Ok(numbers) => numbers,
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    };

    if numbers.is_empty() {
        eprintln!("Die Eingabe enthält keine Zahlen.");
        process::exit(1);
    }

    let top = top_frequent(&numbers, 3);
    for (number, count) in &top {
        println!("{number} {count}");
    }

    println!("{}", product_of(&top));
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    Ok(input)
}

fn parse_numbers(input: &str) -> Result<Vec<i64>, String> {
    let mut numbers = Vec::new();

    for token in input.split_whitespace() {
        match token.parse::<i64>() {
            Ok(number) => numbers.push(number),
            Err(_) => return Err(format!("Keine gültige Zahl: {token}")),
        }
    }

    Ok(numbers)
}

/// Die häufigsten Zahlen, absteigend nach Anzahl.
/// Bei gleicher Anzahl entscheidet die kleinere Zahl.
fn top_frequent(numbers: &[i64], limit: usize) -> Vec<(i64, usize)> {
    let mut counts = HashMap::new();

    for &number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut ranked: Vec<(i64, usize)> = counts.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    ranked.truncate(limit);
    ranked
}

fn product_of(top: &[(i64, usize)]) -> i64 {
    top.iter().map(|(number, _)| number).product()
}

#[cfg(test)]
mod tests {
    use super::{parse_numbers, product_of, top_frequent};

    #[test]
    fn finds_the_three_most_frequent_numbers() {
        let numbers = parse_numbers("1 2 2 3 3 3 4 4 4 4 5 5").unwrap();
        let top = top_frequent(&numbers, 3);
        assert_eq!(top, vec![(4, 4), (3, 3), (2, 2)]);
        assert_eq!(product_of(&top), 24);
    }

    #[test]
    fn returns_fewer_values_when_the_list_has_less_than_three_distinct_numbers() {
        let numbers = parse_numbers("7 7 7 8").unwrap();
        assert_eq!(top_frequent(&numbers, 3), vec![(7, 3), (8, 1)]);
    }
}
