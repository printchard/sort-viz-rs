mod ffi;

use crate::ffi::*;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::env::args;
use std::ffi::CString;

const SCREEN_WIDTH: u32 = 1200;
const SCREEN_HEIGHT: u32 = 800;
const X_PADDING: u32 = 50;
const NUM_RECTS: u32 = 50;
const RECT_HEIGHT: u32 = 800 - Y_PADDING * 2;
const Y_PADDING: u32 = 20;

enum Move {
    Swap(usize, usize),
    Comp(usize, usize),
    Place(usize, i32),
    Done,
}

fn merge_sort(nums: &[i32]) -> Vec<Move> {
    let mut nums = nums.to_vec();
    let mut steps: Vec<Move> = Vec::new();
    let right = nums.len();
    merge_sort_inner(&mut nums, &mut steps, 0, right);
    steps.push(Move::Done);
    steps
}

fn merge_sort_inner(nums: &mut Vec<i32>, steps: &mut Vec<Move>, left: usize, right: usize) {
    if right - left <= 1 {
        return;
    }
    let mid = left + (right - left) / 2;
    merge_sort_inner(nums, steps, left, mid);
    merge_sort_inner(nums, steps, mid, right);
    merge(nums, steps, left, mid, right);
}

fn merge(nums: &mut Vec<i32>, steps: &mut Vec<Move>, left: usize, mid: usize, right: usize) {
    let mut i = left;
    let mut j = mid;
    let mut temp: Vec<i32> = Vec::new();
    while i < mid && j < right {
        steps.push(Move::Comp(i, j));
        if nums[i] < nums[j] {
            temp.push(nums[i]);
            i += 1;
        } else {
            temp.push(nums[j]);
            j += 1;
        }
    }

    while i < mid {
        temp.push(nums[i]);
        i += 1;
    }

    while j < right {
        temp.push(nums[j]);
        j += 1;
    }

    for (idx, num) in temp.iter().enumerate() {
        nums[left + idx] = *num;
        steps.push(Move::Place(left + idx, *num))
    }
}

fn bubble_sort(nums: &[i32]) -> Vec<Move> {
    let mut nums = nums.to_vec();
    let mut steps: Vec<Move> = Vec::new();
    for i in 0..nums.len() - 1 {
        for j in (i + 1)..nums.len() {
            steps.push(Move::Comp(i, j));

            if nums[i] > nums[j] {
                nums.swap(i, j);
                steps.push(Move::Swap(i, j))
            }
        }
    }
    steps.push(Move::Done);
    steps
}

fn draw_rectangles(heights: &[i32], mv: &Move, height: u32) {
    let total_width = (SCREEN_WIDTH - X_PADDING * 2) as i32;
    let n = heights.len() as i32;
    if n <= 0 {
        return;
    }
    let unit = total_width / (3 * n - 1);
    let width = unit * 2;
    let step = unit * 3;

    let used_width = if n > 1 { (n - 1) * step + width } else { width };
    let start_x = X_PADDING as i32 + (total_width - used_width) / 2;
    for i in 0..heights.len() {
        let x = start_x + i as i32 * step;
        let rect_height = height as i32 * heights[i] / heights.len() as i32;
        let y = SCREEN_HEIGHT as i32 - rect_height - Y_PADDING as i32;
        let color = match mv {
            Move::Swap(a, b) if i == *a || i == *b => BLUE,
            Move::Comp(a, b) if i == *a || i == *b => RED,
            Move::Place(idx, _) if i == *idx => GREEN,
            _ => BLACK,
        };

        unsafe {
            DrawRectangle(x as i32, y, width, rect_height, color);
        }
    }
}

fn main() {
    let algo = args().nth(1).unwrap_or("bubble".to_string());

    let mut heights: Vec<i32> = (1..=NUM_RECTS as i32).collect();
    heights.shuffle(&mut thread_rng());

    let steps = match algo.as_str() {
        "merge" => merge_sort(heights.as_slice()),
        _ => bubble_sort(heights.as_slice()),
    };

    let mut time: u32 = 0;
    let mut step: usize = 0;
    let title = CString::new("Sort Viz").unwrap();

    unsafe {
        SetTargetFPS(60);
        InitWindow(SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, title.as_ptr());

        while !WindowShouldClose() {
            BeginDrawing();
            ClearBackground(WHITE);
            draw_rectangles(heights.as_slice(), &steps[step], RECT_HEIGHT);
            EndDrawing();

            if time == 10 {
                if step < steps.len() - 1 {
                    step += 1;
                    if let Move::Swap(a, b) = steps[step] {
                        heights.swap(a, b);
                    } else if let Move::Place(idx, val) = steps[step] {
                        heights[idx] = val
                    }
                }
                time = 0;
            }
            time += 1;
        }
        CloseWindow();
    }
}
