// Solution day 1 for the advent of code by Dave Demers/Producks 2026/12/01

// Create a map -> Use the map value as a counter!
// Use some closure to give me min and max
// closures are hard... what a shit syntax

use std::fs;
use std::collections::HashMap;

#[inline(always)]
fn return_lowest_key(map: &mut HashMap<u32, u32>) -> u32 {
  let result: u32 = map.iter().min_by_key(|&(_key, val)| val).map(|(&key, _val)| key).unwrap_or(0);
  map.remove(&result);
  return result;
}

#[inline(always)]
fn return_max_key(map: &mut HashMap<u32, u32>) -> u32{
  let result: u32 = map.iter().max_by_key(|&(_key, val)| val).map(|(&key, _val)| key).unwrap_or(0);
  map.remove(&result);
  return result;
}

fn main() {
  let mut map: HashMap<u32, u32> = HashMap::new();
  let input: String = fs::read_to_string("input.txt").expect("?");
  for line in input.lines() {
    let val: u32 = line.parse().unwrap();
    if map.contains_key(&val) {
      let value = map.get_mut(&val).unwrap();
      *value = *value + 1;
    } else {
      map.insert(val, 1);
    }
  }
  let mut second_map: HashMap<u32, u32> = map.clone();
  println!("Solution one: {}", return_max_key(&mut map) * return_max_key(&mut map) * return_max_key(&mut map));
  println!("Solution two: {}", return_lowest_key(&mut second_map) * return_lowest_key(&mut second_map) * return_lowest_key(&mut second_map));
}
