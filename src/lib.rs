use rand::prelude::*;
use regex::Regex;

#[derive(Debug, PartialEq)]
struct Command {
  num: String, // TODO: Make custom data type
  die: String,
  bonus: String,
}

#[derive(PartialEq, Debug)]
struct Result {
  rolls: Vec<i16>,
  result: i16,
}

fn parse(input: String) -> Command {
  let re = Regex::new(r"^([1-9][0-9]*|[ad])d([0-9]{1,3})(\s([+\-])\s([0-9]{1,3}))?").unwrap();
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

fn roll(roll: Command) -> Result {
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

  Result { rolls, result }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse_plus() {
    assert_eq!(
      parse("1d20 + 5".to_string()),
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
      parse("30d6 - 20".to_string()),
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
      parse("ad6 - 20".to_string()),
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
      parse("dd6 - 20".to_string()),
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
      parse("1d6".to_string()),
      Command {
        num: "1".to_string(),
        die: "6".to_string(),
        bonus: "0".to_string(),
      }
    );
  }

  #[test]
  fn roll_base() {
    let result = roll(Command {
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
  fn roll_multi() {
    let result = roll(Command {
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
  fn roll_minus() {
    let result = roll(Command {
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
  fn roll_empty() {
    let result = roll(Command {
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
