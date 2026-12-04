// Solution day 3 for the advent of code by Dave Demers/Producks 2026/12/03
// First problem was really easy. The second one was much trickier, I ended up finding a patern that worked while drawing!

// Always looking to your right solve any issue of duplicate square

// First problem solution:
// Check to your right until you find another tree on the same row
// vertical_distance = (top_right - top_left);
// Straight square if (top_right, top_left, top_right + vertical_distance, top_left + vertical_distance) == tree

// Second problem solution:
// Check any row under you if there any square to your right
// horizontal_distance = top_right_corner - top_left_corner;
// vertical_distance = top_right_row - first_row;
// bottom_left_corner_row = top_left_row + horizontal_distance;
// bottom_right_corner_row = top_right_row + horizontal_distance;
// Negative overflow check has to be done before doing the next part or the program will panic
// bottom_left_corner = top_left_corner - vertical_distance;
// bottom_right_corner = top_right_corner - vertical_distance;
// Rotated square if (top_left_corner, top_right_corner, bottom_left_corner, bottom_right_corner) == tree

use std::fs;

fn is_rotated_square(array: &Vec<Vec<usize>>, first_row: usize, second_row: usize, top_left_corner: usize, top_right_corner: usize) -> bool {
  let horizontal_distance: usize = top_right_corner - top_left_corner;
  let vertical_distance: usize = second_row - first_row ;

  let bottom_left_corner_row = array.get(first_row + horizontal_distance);
  let bottom_right_corner_row = array.get(second_row + horizontal_distance);

  match (bottom_left_corner_row, bottom_right_corner_row) {
    (Some(bl_row), Some(br_row)) => {
      if let Some(bl_target) = top_left_corner.checked_sub(vertical_distance)
        && let Some(br_target) = top_right_corner.checked_sub(vertical_distance)
        && bl_row.contains(&bl_target)
        && br_row.contains(&br_target)
      { return true; }
    }
    _ => {}
  }
  false
}

fn is_straight_square (array: &Vec<Vec<usize>>, row: usize, top_left_corner: usize, top_right_corner: usize) -> bool {
  match array.get(row + (top_right_corner - top_left_corner)) {
    Some(r) => {if r.contains(&top_left_corner) && r.contains(&top_right_corner) { return true }}
    None => {}
  }
  false
}

fn main() {
  let input: String = fs::read_to_string("input.txt").expect("?");
  let array: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
  let idx_array: Vec<Vec<usize>> = array.iter().enumerate().map(|(_idx, v)| v.iter().enumerate().filter(|&(_i, c)| *c == '#').map(|(indx, _c)| indx).collect()).collect();
  let mut straight_square_count: u32 = 0;
  let mut rotation_square_count: u32 = 0;

  for (y_idx, vec_idx) in idx_array.iter().enumerate() {
    for first_tree_pos in vec_idx.iter() {
      for (y_check_idx, y_check) in idx_array[y_idx..].iter().enumerate() {
        for second_tree_pos in y_check.iter().filter(|&&idx| idx > *first_tree_pos) {
          if y_check_idx == 0 {
            straight_square_count = straight_square_count + is_straight_square(&idx_array, y_idx, *first_tree_pos, *second_tree_pos) as u32;
          } else {
            rotation_square_count = rotation_square_count + is_rotated_square(&idx_array, y_idx, y_idx + y_check_idx,  *first_tree_pos, *second_tree_pos) as u32;
          }
        }
      }
    }
  }
  println!("First solution: {}", straight_square_count);
  println!("Second solution: {}", straight_square_count + rotation_square_count);
}
