mod ffi;

use crate::ffi::*;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::ffi::CString;

const SCREEN_WIDTH: u32 = 1200;
const SCREEN_HEIGHT: u32 = 800;
const X_PADDING: u32 = 50;
const NUM_RECTS: u32 = 10;
const RECT_HEIGHT: u32 = 800 - Y_PADDING * 2;
const Y_PADDING: u32 = 20;

enum Move {
    Swap(usize, usize),
    Comp(usize, usize),
    Done,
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
    let width: f32 = 2.0 * (SCREEN_WIDTH - X_PADDING * 2) as f32 / (3 * heights.len() - 1) as f32;
    let mut x: f32 = X_PADDING as f32;
    for i in 0..heights.len() {
        let rect_height: f32 = height as f32 * (heights[i] as f32 / NUM_RECTS as f32);
        let y: f32 = SCREEN_HEIGHT as f32 - rect_height - Y_PADDING as f32;
        unsafe {
            match mv {
                &Move::Swap(a, b) if i == a || i == b => DrawRectangle(
                    x as i32,
                    y.floor() as i32,
                    width.floor() as i32,
                    rect_height.floor() as i32,
                    BLUE,
                ),
                &Move::Comp(a, b) if i == a || i == b => DrawRectangle(
                    x as i32,
                    y.floor() as i32,
                    width.floor() as i32,
                    rect_height.floor() as i32,
                    RED,
                ),
                _ => DrawRectangle(
                    x as i32,
                    y.floor() as i32,
                    width.floor() as i32,
                    rect_height.floor() as i32,
                    BLACK,
                ),
            }
        }
        x += width * 1.5;
    }
}

fn main() {
    let mut heights: Vec<i32> = (1..=NUM_RECTS as i32).collect();
    heights.shuffle(&mut thread_rng());
    let steps = bubble_sort(heights.as_slice());
    let mut time: u32 = 0;
    let mut step: usize = 0;
    let title = CString::new("Hello from rust!").unwrap();

    unsafe {
        SetTargetFPS(60);
        InitWindow(1200, 800, title.as_ptr());

        while !WindowShouldClose() {
            BeginDrawing();
            ClearBackground(WHITE);
            draw_rectangles(heights.as_slice(), &steps[step], RECT_HEIGHT);
            EndDrawing();

            if time == 30 {
                if step < steps.len() - 1 {
                    step += 1;
                    if let Move::Swap(a, b) = steps[step] {
                        heights.swap(a, b);
                    }
                }
                time = 0;
            }
            time += 1;
        }
        CloseWindow();
    }
}
