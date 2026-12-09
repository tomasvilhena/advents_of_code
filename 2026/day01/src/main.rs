use std::collections::HashMap;

use serde::de::value;

fn main() {
  //Initial non optimal solution
  let file_data = include_str!("../data.txt");
  let mut data_map = HashMap::new();

  let mut number: Vec<i32> = vec![];
  let mut highest_value: i32 = 0;
  let mut common_line = "";

  for line in file_data.lines() {
    let count = data_map.entry(line).or_insert(0);
    *count += 1;

    if *count > highest_value {
      highest_value = *count;
      common_line = line.clone();
    }
  }

  number.push(common_line.parse::<i32>().unwrap());

  data_map.remove(common_line);

  highest_value = 0;
  for (key, value) in &data_map {
    if *value > highest_value {
      highest_value = *value;
      common_line = key.clone();
    }
  }

  number.push(common_line.parse::<i32>().unwrap());

  data_map.remove(common_line);

  highest_value = 0;
  for (key, value) in &data_map {
    if *value > highest_value {
      highest_value = *value;
      common_line = key.clone();
    }
  }

  number.push(common_line.parse::<i32>().unwrap());

  data_map.remove(common_line);

  print!(
    "{}",
    number.get(0).unwrap() * number.get(1).unwrap() * number.get(2).unwrap()
  );
}
