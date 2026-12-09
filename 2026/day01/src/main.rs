use std::{collections::HashMap, hash::Hash};

//we declrare the function, receivign a vecotr of i32 and returning one as well
fn most_occurring(list: Vec<i32>) -> Vec<i32> {
  //in this function we then make a hashmap, in which we will initially store the value
  //as well as the amount of times that value showed up
  let mut counters: HashMap<i32, i32> = HashMap::new();

  //entry(value) looks for an entry with the value specified as key, then or_insert(0) puts a 0 in
  //that value if the key does nto currently exist on the list, then we have a dereference
  //to get the value of the mutable reference and we increment sadi value by 1
  for value in list {
    *counters.entry(value).or_insert(0) += 1;
  }

  //we then create a vecotr where we collect each of the hashmaps values, into an vecotr as tuples
  //so (i32, i32)

  let mut entries: Vec<_> = counters.iter().collect();

  //we then sort our list of touples by descending order
  //to do this we compare each next position with the current, and put the biggest one first
  entries.sort_by(|a, b| b.1.cmp(a.1));

  //we then iterate the list, we pick the top 3 elements of said list or the first 3, and we grab
  //only the key value ignoring the amout of times it showed up as it is no longer needed and we
  //collect all 3 into their own vector again
  entries.iter().take(3).map(|x| *x.0).collect()
}

//for part 2 we use the same idea but we sort by ascending instead so we can collect the 3
//less common ones
fn least_occurring(list: Vec<i32>) -> Vec<i32> {
  let mut counters: HashMap<i32, i32> = HashMap::new();

  for value in list {
    *counters.entry(value).or_insert(0) += 1;
  }

  let mut entries: Vec<_> = counters.iter().collect();

  entries.sort_by(|a, b| a.1.cmp(b.1));
  entries.iter().take(3).map(|x| *x.0).collect()
}

fn main() {
  // //Initial non optimal solution
  // let file_data = include_str!("../data.txt");
  // let mut data_map = HashMap::new();
  //
  // let mut number: Vec<i32> = vec![];
  // let mut highest_value: i32 = 0;
  // let mut common_line = "";
  //
  // for line in file_data.lines() {
  //   let count = data_map.entry(line).or_insert(0);
  //   *count += 1;
  //
  //   if *count > highest_value {
  //     highest_value = *count;
  //     common_line = line.clone();
  //   }
  // }
  //
  // number.push(common_line.parse::<i32>().unwrap());
  //
  // data_map.remove(common_line);
  //
  // highest_value = 0;
  // for (key, value) in &data_map {
  //   if *value > highest_value {
  //     highest_value = *value;
  //     common_line = key.clone();
  //   }
  // }
  //
  // number.push(common_line.parse::<i32>().unwrap());
  //
  // data_map.remove(common_line);
  //
  // highest_value = 0;
  // for (key, value) in &data_map {
  //   if *value > highest_value {
  //     highest_value = *value;
  //     common_line = key.clone();
  //   }
  // }
  //
  // number.push(common_line.parse::<i32>().unwrap());
  //
  // data_map.remove(common_line);
  //
  // print!(
  //   "{}",
  //   number.get(0).unwrap() * number.get(1).unwrap() * number.get(2).unwrap()
  // );

  // we start by reading the file into a string, then we use the method lines,
  // which splits said stirng into several lines and iterates them, for each line we use a map
  // converting each line into an integer, then we use collect to grab eahc integer into the
  // variable
  // thus converting the stirng of lines of numbers into a vec of i32
  let file_data: Vec<i32> = include_str!("../data.txt")
    .lines()
    .map(|x| x.parse::<i32>().unwrap())
    .collect();

  //we then clal the function that identifies the 3 most ocurring ones and we iterate all 3 and use
  //the product function from rust to aquire the result of multiplying all 3 togheter
  println!(
    "{}",
    most_occurring(file_data.clone()).iter().product::<i32>()
  );
  print!("{}", least_occurring(file_data).iter().product::<i32>());
}
