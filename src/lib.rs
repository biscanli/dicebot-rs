//use rand::Rng;
use regex::Regex;

#[derive(Debug, PartialEq)]
struct Roll {
  num: String, // TODO: Make custom data type
  die: String,
  bonus: String,
}

fn parse(input: String) -> Roll {
  let re = Regex::new(r"([1-9ad]{1}[0-9]*)d([0-9]{1,3})\s([+\-]{1})\s([0-9]{1,3})").unwrap();
  if let Some(caps) = re.captures(&input) {
    if caps.len() == 5 {
      Roll {
        num: caps[1].to_string(),
        die: caps[2].to_string(),
        bonus: format!("{}{}", caps[3].to_string(), caps[4].to_string()),
      }
    } else {
      panic!("Shit, {} captured", caps.len());
    }
  } else {
    panic!("Nothing captured!");
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse_plus() {
    assert_eq!(
      parse("1d20 + 5".to_string()),
      Roll {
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
      Roll {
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
      Roll {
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
      Roll {
        num: "d".to_string(),
        die: "6".to_string(),
        bonus: "-20".to_string(),
      }
    );
  }
  #[test]
  fn parse_bonusless() {
    assert_eq!(
      parse("dd6".to_string()),
      Roll {
        num: "d".to_string(),
        die: "6".to_string(),
        bonus: "".to_string(),
      }
    );
  }
}
