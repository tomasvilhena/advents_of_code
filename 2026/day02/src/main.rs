fn main() {
  let robot_program = include_str!("../data.txt").to_string();

  let paths = String::from("roygbv");
  let mut distance = 0;
  let mut current_position_in_path = 0;

  for character in robot_program.chars() {
    if !character.is_alphabetic() {
      break;
    }

    loop {
      current_position_in_path += 1;

      if current_position_in_path == paths.len() {
        current_position_in_path = 0;
      }

      distance += 1;

      if paths.chars().nth(current_position_in_path).unwrap() == character {
        break;
      }
    }

    println!(
      "{} took {} steps, current position {}",
      character, distance, current_position_in_path
    );
  }

  println!("{}", distance);
}
