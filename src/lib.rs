use std::{fmt::Display, result};

use rand::prelude::*;
use regex::Regex;

#[derive(Debug, PartialEq)]
struct Command {
  num: String, // TODO: Make custom data type
  die: String,
  bonus: String,
}

#[derive(PartialEq, Debug)]
struct Outcome {
  rolls: Vec<i16>,
  result: i16,
}

impl Display for Outcome {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "Rolls {:?} with result = {}", self.rolls, self.result)
  }
}

fn parse(input: String) -> Command {
  let re =
    Regex::new(r"^!roll ([1-9][0-9]*|[ad])d([0-9]{1,3})(\s*([+\-])\s*([0-9]{1,3}))?").unwrap();
  if let Some(caps) = re.captures(&input) {
    if caps.get(4) != None {
      println!("{:?}", caps);
      Command {
        num: caps[1].to_string(),
        die: caps[2].to_string(),
        bonus: format!("{}{}", caps[4].to_string(), caps[5].to_string()),
      }
    } else if caps.get(2) != None {
      Command {
        num: caps[1].to_string(),
        die: caps[2].to_string(),
        bonus: "0".to_string(),
      }
    } else {
      panic!("Shit, {} captured", caps.len());
    }
  } else {
    panic!("Nothing captured!");
  }
}

fn generate_result(roll: Command) -> Outcome {
  let mut rng = rand::rng();
  let mut rolls = vec![];
  let die: i16 = roll.die.parse().expect("Shit!");
  let bonus: i16 = roll.bonus.parse().expect("Shit!");
  let result: i16;

  if roll.num == "a" {
    for _ in 1..=2 {
      rolls.push(rng.random_range(1..=die));
    }
    result = rolls.iter().max().unwrap() + bonus;
  } else if roll.num == "d" {
    for _ in 1..=2 {
      rolls.push(rng.random_range(1..=die));
    }
    result = rolls.iter().min().unwrap() + bonus;
  } else {
    let count: u8 = roll.num.parse().expect("Shit!");
    for _ in 1..=count {
      rolls.push(rng.random_range(1..=die));
    }
    result = rolls.iter().sum::<i16>() + bonus;
  }

  Outcome { rolls, result }
}

pub fn roll(input: String) -> String {
  format!("{}", generate_result(parse(input)))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse_plus() {
    assert_eq!(
      parse("!roll 1d20 + 5".to_string()),
      Command {
        num: "1".to_string(),
        die: "20".to_string(),
        bonus: "+5".to_string(),
      }
    );
  }
  #[test]
  fn parse_minus() {
    assert_eq!(
      parse("!roll 30d6 - 20".to_string()),
      Command {
        num: "30".to_string(),
        die: "6".to_string(),
        bonus: "-20".to_string(),
      }
    );
  }
  #[test]
  fn parse_adv() {
    assert_eq!(
      parse("!roll ad6 - 20".to_string()),
      Command {
        num: "a".to_string(),
        die: "6".to_string(),
        bonus: "-20".to_string(),
      }
    );
  }
  #[test]
  fn parse_dis() {
    assert_eq!(
      parse("!roll dd6 - 20".to_string()),
      Command {
        num: "d".to_string(),
        die: "6".to_string(),
        bonus: "-20".to_string(),
      }
    );
  }
  #[test]
  fn parse_bonusless() {
    assert_eq!(
      parse("!roll 1d6".to_string()),
      Command {
        num: "1".to_string(),
        die: "6".to_string(),
        bonus: "0".to_string(),
      }
    );
  }

  #[test]
  fn generate_outcome_base() {
    let result = generate_result(Command {
      num: "1".to_string(),
      die: "20".to_string(),
      bonus: "+5".to_string(),
    });
    // Equal length
    println!("{:?}", result.rolls);
    assert_eq!(result.rolls.len(), 1);

    // Equal value
    assert_eq!(result.rolls[0] + 5, result.result);
  }

  #[test]
  fn generate_outcome_multi() {
    let result = generate_result(Command {
      num: "8".to_string(),
      die: "6".to_string(),
      bonus: "+2".to_string(),
    });
    // Equal length
    println!("{:?}", result.rolls);
    assert_eq!(result.rolls.len(), 8);

    // Equal value
    assert_eq!(result.rolls.iter().sum::<i16>() + 2, result.result);
  }

  #[test]
  fn generate_outcome_minus() {
    let result = generate_result(Command {
      num: "1".to_string(),
      die: "20".to_string(),
      bonus: "-5".to_string(),
    });
    // Equal length
    println!("{:?}", result.rolls);
    assert_eq!(result.rolls.len(), 1);

    // Equal value
    assert_eq!(result.rolls[0] - 5, result.result);
  }

  #[test]
  fn generate_outcome_empty() {
    let result = generate_result(Command {
      num: "1".to_string(),
      die: "20".to_string(),
      bonus: "0".to_string(),
    });
    // Equal length
    println!("{:?}", result.rolls);
    assert_eq!(result.rolls.len(), 1);

    // Equal value
    assert_eq!(result.rolls[0], result.result);
  }
}
