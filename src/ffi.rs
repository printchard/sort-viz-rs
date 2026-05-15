#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

pub const WHITE: Color = Color {
    r: 255,
    g: 255,
    b: 255,
    a: 255,
};
pub const RED: Color = Color {
    r: 255,
    g: 0,
    b: 0,
    a: 255,
};
pub const BLACK: Color = Color {
    r: 0,
    g: 0,
    b: 0,
    a: 255,
};
pub const BLUE: Color = Color {
    r: 0,
    g: 121,
    b: 241,
    a: 255,
};
pub const GREEN: Color = Color {
    r: 0,
    g: 228,
    b: 48,
    a: 255,
};

#[link(name = "raylib")]
unsafe extern "C" {
    pub unsafe fn InitWindow(width: i32, height: i32, title: *const i8);
    pub unsafe fn CloseWindow();
    pub unsafe fn WindowShouldClose() -> bool;
    pub unsafe fn BeginDrawing();
    pub unsafe fn EndDrawing();
    pub unsafe fn ClearBackground(color: Color);
    pub unsafe fn SetTargetFPS(fps: i32);
    pub unsafe fn DrawRectangle(x: i32, y: i32, width: i32, height: i32, color: Color);
}
