// Solution day 2 for the advent of code by Dave Demers/Producks 2026/12/02

// First solution is a rotating buffer
// The amount in the match case will always line up with what the number is supposed to be next.
// So we don't have to keep track of the position since the rotation take care of it.

// Second solution kind of sucks but work.
// The string is just sorted in a certain way and fed back to solution one.
// A one pass was probably possible but that will do for today :)

use std::fs;

fn calculate_result(input: &String) -> u32 {
  let mut lookup: [u32; 6] = [6, 1, 2, 3, 4, 5];
  let mut result: u32 = 0;
  for c in input.chars() {
    let index: usize = match c {
      'r' => 0,
      'o' => 1,
      'y' => 2,
      'g' => 3,
      'b' => 4,
      'v' => 5,
      _ => continue,
    };
    let val = lookup[index];
    result = result + val as u32;
    lookup.rotate_right(val as usize);
  }
  return result;
}

fn main() {
  let input: String = fs::read_to_string("input.txt").expect("?");
  println!("First result = {}", calculate_result(&input));
  let mut input_vec: Vec<char> = input.chars().collect();
  input_vec.sort_by_key(|&c| match c {
      'r' => 0,
      'o' => 5,
      'y' => 4,
      'g' => 3,
      'b' => 2,
      'v' => 1,
      _ => 69,
  });
  println!("Second result = {}", calculate_result(&input_vec.iter().collect()));
}
