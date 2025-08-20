use std::fmt::Display;

use rand::prelude::*;
use regex::Regex;

pub struct Data {} // User data, which is stored and accessible in all command invocations
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[derive(Debug, PartialEq)]
struct Command {
  num: Count,
  die: i16,
  bonus: i16,
}

#[derive(Debug, PartialEq)]
enum Count {
  Effect(char),
  Number(i16),
}

impl Count {
  fn new(s: &str) -> Count {
    match s {
      "a" => Count::Effect('a'),
      "d" => Count::Effect('d'),
      other => Count::Number(num_parse(other)),
    }
  }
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

/// Show the help menu
#[poise::command(track_edits, slash_command)]
pub async fn help(
  ctx: Context<'_>,
  #[description = "Specific command to show help about"]
  #[autocomplete = "poise::builtins::autocomplete_command"]
  command: Option<String>,
) -> Result<(), Error> {
  poise::builtins::help(
    ctx,
    command.as_deref(),
    poise::builtins::HelpConfiguration {
      extra_text_at_bottom: "This is a bot made for rolling dice.",
      ..Default::default()
    },
  )
  .await?;
  Ok(())
}

/// Rolls the dice depending on a given expression
#[poise::command(slash_command)]
pub async fn roll(
  ctx: Context<'_>,
  #[description = "Dice expression: <E.g. 1d20+5, ad20-3, dd20>"] dice: String,
) -> Result<(), Error> {
  println!("Rolling {}", &dice);
  let response = match parse(&dice) {
    Ok(parsed) => format!("{}", generate_result(parsed)),
    Err(..) => format!(
      "Couldn't parse `{}`, try following the syntax{} For example{}",
      dice, "```<number-or-a|d>d<die-size><any-bonus>```", "```1d20+3```"
    ),
  };
  ctx.say(response).await?;
  println!("Rolled!");
  Ok(())
}

/// Parse the dice roll command
fn parse(input: &str) -> Result<Command, Error> {
  let re = Regex::new(r"^([1-9][0-9]*|[ad])d([0-9]{1,3})(\s*([+\-])\s*([0-9]{1,3}))?")
    .expect("Regex couldn't be constructed");

  if let Some(caps) = re.captures(input) {
    if caps.get(4) != None {
      Ok(Command {
        num: Count::new(&caps[1]),
        die: num_parse(&caps[2]),
        bonus: num_parse(&format!("{}{}", &caps[4], &caps[5])),
      })
    } else if caps.get(2) != None {
      Ok(Command {
        num: Count::new(&caps[1]),
        die: num_parse(&caps[2]),
        bonus: 0,
      })
    } else {
      Err(format!("Shit, {} captured", caps.len()).into())
    }
  } else {
    Err(format!("Nothing captured!").into())
  }
}

/// Centralize expcet message of number parsing
fn num_parse(s: &str) -> i16 {
  s.parse()
    .expect("Parsing went wrong, regex gave bad match!")
}

/// Generate the roll result
fn generate_result(roll: Command) -> Outcome {
  let mut rng = rand::rng();
  let mut rolls = vec![];
  let result: i16;

  match roll.num {
    Count::Effect(ef) => {
      for _ in 1..=2 {
        rolls.push(rng.random_range(1..=roll.die));
      }
      result = match ef {
        'a' => rolls.iter().max().unwrap() + roll.bonus,
        'b' => rolls.iter().min().unwrap() + roll.bonus,
        _ => panic!("Parsing went wrong, regex gave bad match!"),
      };
    }
    Count::Number(count) => {
      for _ in 1..=count {
        rolls.push(rng.random_range(1..=roll.die));
      }
      result = rolls.iter().sum::<i16>() + roll.bonus;
    }
  }
  Outcome { rolls, result }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse_plus() {
    assert_eq!(
      parse(&"1d20 + 5").unwrap(),
      Command {
        num: Count::new("1"),
        die: 20,
        bonus: 5,
      }
    );
  }
  #[test]
  fn parse_minus() {
    assert_eq!(
      parse(&"30d6 - 20").unwrap(),
      Command {
        num: Count::new("30"),
        die: 6,
        bonus: -20,
      }
    );
  }
  #[test]
  fn parse_adv() {
    assert_eq!(
      parse(&"ad6 - 20").unwrap(),
      Command {
        num: Count::new("a"),
        die: 6,
        bonus: -20,
      }
    );
  }
  #[test]
  fn parse_dis() {
    assert_eq!(
      parse(&"dd6 - 20").unwrap(),
      Command {
        num: Count::new("d"),
        die: 6,
        bonus: -20,
      }
    );
  }
  #[test]
  fn parse_bonusless() {
    assert_eq!(
      parse(&"1d6").unwrap(),
      Command {
        num: Count::new("1"),
        die: 6,
        bonus: 0,
      }
    );
  }

  #[test]
  fn generate_outcome_base() {
    let result = generate_result(Command {
      num: Count::new("1"),
      die: 20,
      bonus: 5,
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
      num: Count::new("8"),
      die: 6,
      bonus: 2,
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
      num: Count::new("1"),
      die: 20,
      bonus: -5,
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
      num: Count::new("1"),
      die: 20,
      bonus: 0,
    });
    // Equal length
    println!("{:?}", result.rolls);
    assert_eq!(result.rolls.len(), 1);

    // Equal value
    assert_eq!(result.rolls[0], result.result);
  }
}
