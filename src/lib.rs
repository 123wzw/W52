#![no_std]

//! # Embedded Graphics Library
//!
//! A no_std graphics library providing basic drawing primitives and a framebuffer interface.
//!
//! ## Features
//! - Draw pixels, lines, rectangles, and circles
//! - Framebuffer abstraction for simulating video memory
//! - Compatible with no_std environments

/// Represents an RGB color
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    /// Create a new color from RGB values
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }

    /// Black color
    pub const BLACK: Color = Color::new(0, 0, 0);
    /// White color
    pub const WHITE: Color = Color::new(255, 255, 255);
    /// Red color
    pub const RED: Color = Color::new(255, 0, 0);
    /// Green color
    pub const GREEN: Color = Color::new(0, 255, 0);
    /// Blue color
    pub const BLUE: Color = Color::new(0, 0, 255);
    /// Yellow color
    pub const YELLOW: Color = Color::new(255, 255, 0);
    /// Cyan color
    pub const CYAN: Color = Color::new(0, 255, 255);
    /// Magenta color
    pub const MAGENTA: Color = Color::new(255, 0, 255);

    /// Linearly interpolate between two colors
    /// `t` should be in the range [0, 1]
    pub fn lerp(self, other: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let r = self.r as f32 + (other.r as f32 - self.r as f32) * t;
        let g = self.g as f32 + (other.g as f32 - self.g as f32) * t;
        let b = self.b as f32 + (other.b as f32 - self.b as f32) * t;
        Color::new(r as u8, g as u8, b as u8)
    }

    /// Blend this color with a background color using alpha
    /// `alpha` should be in the range [0, 1]
    pub fn blend(self, bg: Color, alpha: f32) -> Color {
        let alpha = alpha.clamp(0.0, 1.0);
        let r = (self.r as f32 * alpha + bg.r as f32 * (1.0 - alpha)) as u8;
        let g = (self.g as f32 * alpha + bg.g as f32 * (1.0 - alpha)) as u8;
        let b = (self.b as f32 * alpha + bg.b as f32 * (1.0 - alpha)) as u8;
        Color::new(r, g, b)
    }
}

/// 16x16 点阵字形数据
/// 每个字符使用 32 字节表示（16 行 x 2 字节 = 32 字节）
#[derive(Copy, Clone, Debug)]
pub struct Glyph16x16 {
    pub data: [u8; 32],
}

impl Glyph16x16 {
    /// 创建一个空的字形
    pub const fn empty() -> Self {
        Glyph16x16 { data: [0; 32] }
    }

    /// 检查指定像素是否被设置
    pub fn pixel_at(&self, x: usize, y: usize) -> bool {
        if x >= 16 || y >= 16 {
            return false;
        }
        let byte_idx = y * 2 + x / 8;
        let bit_idx = 7 - (x % 8);
        (self.data[byte_idx] >> bit_idx) & 1 != 0
    }
}

/// 16x16 点阵中文字库
pub struct Font16x16 {
    glyphs: &'static [(char, Glyph16x16)],
}

impl Font16x16 {
    /// 创建一个新的字库
    pub const fn new(glyphs: &'static [(char, Glyph16x16)]) -> Self {
        Font16x16 { glyphs }
    }

    /// 查找指定字符的字形
    pub fn get_glyph(&self, c: char) -> Option<&Glyph16x16> {
        for (gc, glyph) in self.glyphs {
            if *gc == c {
                return Some(glyph);
            }
        }
        None
    }

    /// 获取字符宽度（固定 16 像素）
    pub const fn char_width(&self) -> usize {
        16
    }

    /// 获取字符高度（固定 16 像素）
    pub const fn char_height(&self) -> usize {
        16
    }
}

/// 示例 16x16 点阵字库（包含常用中文字符）
pub mod example_font {
    use super::{Font16x16, Glyph16x16};

    macro_rules! glyph {
        ($($bytes:expr),*) => {
            Glyph16x16 { data: [$($bytes),*] }
        };
    }

    const GLYPH_ZHONG: Glyph16x16 = glyph!(
        0x00, 0x00, 0x01, 0x80, 0x01, 0x80, 0x01, 0x80,
        0x7F, 0xFE, 0x41, 0x82, 0x41, 0x82, 0x41, 0x82,
        0x41, 0x82, 0x41, 0x82, 0x41, 0x82, 0x41, 0x82,
        0x7F, 0xFE, 0x01, 0x80, 0x01, 0x80, 0x01, 0x80
    );

    const GLYPH_WEN: Glyph16x16 = glyph!(
        0x00, 0x00, 0x00, 0x40, 0x00, 0x40, 0x1F, 0xFC,
        0x10, 0x44, 0x10, 0x44, 0x10, 0x44, 0x1F, 0xFC,
        0x10, 0x44, 0x10, 0x44, 0x10, 0x44, 0x1F, 0xFC,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
    );

    const GLYPH_HUA: Glyph16x16 = glyph!(
        0x00, 0x00, 0x10, 0x08, 0x10, 0x08, 0x10, 0x08,
        0x1F, 0xF8, 0x10, 0x08, 0x10, 0x08, 0x1F, 0xF8,
        0x10, 0x08, 0x10, 0x08, 0x10, 0x08, 0x1F, 0xF8,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
    );

    const GLYPH_RUST: Glyph16x16 = glyph!(
        0x00, 0x00, 0x00, 0x00, 0x3E, 0x3E, 0x22, 0x22,
        0x3E, 0x3E, 0x22, 0x22, 0x22, 0x3E, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
    );

    const GLYPH_HELLO: Glyph16x16 = glyph!(
        0x00, 0x00, 0x00, 0x00, 0x41, 0x08, 0x41, 0x08,
        0x7F, 0xF8, 0x41, 0x08, 0x41, 0x08, 0x41, 0x08,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
    );

    const GLYPH_SHI: Glyph16x16 = glyph!(
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F, 0xF8,
        0x20, 0x08, 0x20, 0x08, 0x20, 0x08, 0x20, 0x08,
        0x20, 0x08, 0x20, 0x08, 0x20, 0x08, 0x3F, 0xF8,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
    );

    const GLYPH_JIE: Glyph16x16 = glyph!(
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x01, 0x00,
        0x3F, 0xF8, 0x01, 0x00, 0x01, 0x00, 0x01, 0x00,
        0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x3F, 0xF8,
        0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00
    );

    const GLYPH_A: Glyph16x16 = glyph!(
        0x00, 0x00, 0x00, 0x00, 0x0E, 0x00, 0x11, 0x00,
        0x11, 0x00, 0x11, 0x00, 0x1F, 0x00, 0x11, 0x00,
        0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
    );

    pub static FONT_DATA: &[(char, Glyph16x16)] = &[
        ('中', GLYPH_ZHONG),
        ('文', GLYPH_WEN),
        ('化', GLYPH_HUA),
        ('R', GLYPH_RUST),
        ('H', GLYPH_HELLO),
        ('世', GLYPH_SHI),
        ('界', GLYPH_JIE),
        ('A', GLYPH_A),
    ];

    /// 获取示例字库
    pub fn font() -> Font16x16 {
        Font16x16::new(FONT_DATA)
    }
}

/// A framebuffer for simulating video memory
pub struct Framebuffer<'a> {
    width: usize,
    height: usize,
    buffer: &'a mut [Color],
}

impl<'a> Framebuffer<'a> {
    /// Create a new framebuffer with the given dimensions and buffer
    ///
    /// # Panics
    /// Panics if the buffer length is less than width * height
    pub fn new(width: usize, height: usize, buffer: &'a mut [Color]) -> Self {
        assert!(
            buffer.len() >= width * height,
            "Buffer too small for framebuffer"
        );
        Framebuffer {
            width,
            height,
            buffer,
        }
    }

    /// Get the width of the framebuffer
    pub fn width(&self) -> usize {
        self.width
    }

    /// Get the height of the framebuffer
    pub fn height(&self) -> usize {
        self.height
    }

    /// Get the buffer length
    pub fn buffer_len(&self) -> usize {
        self.buffer.len()
    }

    /// Get a reference to the internal buffer
    pub fn buffer(&self) -> &[Color] {
        self.buffer
    }

    /// Get a mutable reference to the internal buffer
    pub fn buffer_mut(&mut self) -> &mut [Color] {
        self.buffer
    }

    /// Clear the framebuffer with the given color
    pub fn clear(&mut self, color: Color) {
        for pixel in self.buffer.iter_mut() {
            *pixel = color;
        }
    }

    /// Draw a pixel at the given coordinates
    ///
    /// If the coordinates are outside the framebuffer, this does nothing
    pub fn draw_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let idx = (y as usize) * self.width + (x as usize);
            self.buffer[idx] = color;
        }
    }

    /// Get the color of a pixel at the given coordinates
    ///
    /// Returns None if the coordinates are outside the framebuffer
    pub fn get_pixel(&self, x: i32, y: i32) -> Option<Color> {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let idx = (y as usize) * self.width + (x as usize);
            Some(self.buffer[idx])
        } else {
            None
        }
    }

    /// Draw a line from (x1, y1) to (x2, y2) using Bresenham's algorithm
    pub fn draw_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: Color) {
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut err = if dx > dy { dx / 2 } else { -dy / 2 };
        let mut x = x1;
        let mut y = y1;

        loop {
            self.draw_pixel(x, y, color);
            if x == x2 && y == y2 {
                break;
            }
            let e2 = err;
            if e2 > -dx {
                err -= dy;
                x += sx;
            }
            if e2 < dy {
                err += dx;
                y += sy;
            }
        }
    }

    /// Draw an anti-aliased line from (x1, y1) to (x2, y2) using Xiaolin Wu's algorithm
    pub fn draw_line_aa(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: Color) {
        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let adx = dx.abs();
        let ady = dy.abs();

        if adx < 0.001 && ady < 0.001 {
            self.draw_pixel(x1, y1, color);
            return;
        }

        if adx > ady {
            let (x_start, y_start, x_end, y_end) = if x1 <= x2 {
                (x1 as f32, y1 as f32, x2 as f32, y2 as f32)
            } else {
                (x2 as f32, y2 as f32, x1 as f32, y1 as f32)
            };

            let gradient = if adx > 0.001 { dy / dx } else { 0.0 };
            let mut y = y_start + gradient * (x_start.floor() + 1.0 - x_start);

            let x_start_int = x_start.floor() as i32;
            let x_end_int = x_end.floor() as i32;

            self.plot_aa(x_start_int, y_start.floor() as i32, color, 1.0 - (x_start.fract()));
            self.plot_aa(x_start_int, y_start.floor() as i32 + 1, color, x_start.fract());

            for x in (x_start_int + 1)..x_end_int {
                let y_int = y.floor() as i32;
                let y_fract = y.fract();
                self.plot_aa(x, y_int, color, 1.0 - y_fract);
                self.plot_aa(x, y_int + 1, color, y_fract);
                y += gradient;
            }

            self.plot_aa(x_end_int, y_end.floor() as i32, color, x_end.fract());
            self.plot_aa(x_end_int, y_end.floor() as i32 + 1, color, 1.0 - x_end.fract());
        } else {
            let (x_start, y_start, x_end, y_end) = if y1 <= y2 {
                (x1 as f32, y1 as f32, x2 as f32, y2 as f32)
            } else {
                (x2 as f32, y2 as f32, x1 as f32, y1 as f32)
            };

            let gradient = if ady > 0.001 { dx / dy } else { 0.0 };
            let mut x = x_start + gradient * (y_start.floor() + 1.0 - y_start);

            let y_start_int = y_start.floor() as i32;
            let y_end_int = y_end.floor() as i32;

            self.plot_aa(x_start.floor() as i32, y_start_int, color, 1.0 - (y_start.fract()));
            self.plot_aa(x_start.floor() as i32 + 1, y_start_int, color, y_start.fract());

            for y in (y_start_int + 1)..y_end_int {
                let x_int = x.floor() as i32;
                let x_fract = x.fract();
                self.plot_aa(x_int, y, color, 1.0 - x_fract);
                self.plot_aa(x_int + 1, y, color, x_fract);
                x += gradient;
            }

            self.plot_aa(x_end.floor() as i32, y_end_int, color, y_end.fract());
            self.plot_aa(x_end.floor() as i32 + 1, y_end_int, color, 1.0 - y_end.fract());
        }
    }

    fn plot_aa(&mut self, x: i32, y: i32, color: Color, alpha: f32) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let idx = (y as usize) * self.width + (x as usize);
            let bg = self.buffer[idx];
            self.buffer[idx] = color.blend(bg, alpha);
        }
    }

    /// Draw a rectangle with top-left corner at (x, y) and given width and height
    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.draw_line(x, y, x + w - 1, y, color);
        self.draw_line(x + w - 1, y, x + w - 1, y + h - 1, color);
        self.draw_line(x + w - 1, y + h - 1, x, y + h - 1, color);
        self.draw_line(x, y + h - 1, x, y, color);
    }

    /// Draw a filled rectangle
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for dy in 0..h {
            for dx in 0..w {
                self.draw_pixel(x + dx, y + dy, color);
            }
        }
    }

    /// Draw a circle with center at (cx, cy) and radius r using the midpoint circle algorithm
    pub fn draw_circle(&mut self, cx: i32, cy: i32, r: i32, color: Color) {
        let mut x = 0;
        let mut y = r;
        let mut d = 1 - r;

        while x <= y {
            self.draw_pixel(cx + x, cy + y, color);
            self.draw_pixel(cx + y, cy + x, color);
            self.draw_pixel(cx - x, cy + y, color);
            self.draw_pixel(cx - y, cy + x, color);
            self.draw_pixel(cx + x, cy - y, color);
            self.draw_pixel(cx + y, cy - x, color);
            self.draw_pixel(cx - x, cy - y, color);
            self.draw_pixel(cx - y, cy - x, color);

            if d < 0 {
                d += 2 * x + 3;
            } else {
                d += 2 * (x - y) + 5;
                y -= 1;
            }
            x += 1;
        }
    }

    /// Draw a filled circle
    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: Color) {
        let mut x = 0;
        let mut y = r;
        let mut d = 1 - r;

        while x <= y {
            for i in (cx - x)..=(cx + x) {
                self.draw_pixel(i, cy + y, color);
                self.draw_pixel(i, cy - y, color);
            }
            for i in (cx - y)..=(cx + y) {
                self.draw_pixel(i, cy + x, color);
                self.draw_pixel(i, cy - x, color);
            }

            if d < 0 {
                d += 2 * x + 3;
            } else {
                d += 2 * (x - y) + 5;
                y -= 1;
            }
            x += 1;
        }
    }

    /// 在指定位置绘制一个 16x16 点阵字符
    /// 如果字符不在字库中，则不绘制任何内容
    pub fn draw_char(&mut self, x: i32, y: i32, c: char, color: Color, font: &Font16x16) {
        if let Some(glyph) = font.get_glyph(c) {
            for gy in 0..16 {
                for gx in 0..16 {
                    if glyph.pixel_at(gx, gy) {
                        self.draw_pixel(x + gx as i32, y + gy as i32, color);
                    }
                }
            }
        }
    }

    /// 在指定位置绘制中文字符串
    /// 字符间距为 spacing 像素
    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, color: Color, font: &Font16x16) {
        let mut cx = x;
        let char_width = font.char_width() as i32;
        for c in text.chars() {
            self.draw_char(cx, y, c, color, font);
            cx += char_width;
        }
    }

    /// 在指定位置绘制中文字符串（带自定义间距）
    pub fn draw_text_spaced(
        &mut self,
        x: i32,
        y: i32,
        text: &str,
        color: Color,
        font: &Font16x16,
        spacing: i32,
    ) {
        let mut cx = x;
        let char_width = font.char_width() as i32;
        for c in text.chars() {
            self.draw_char(cx, y, c, color, font);
            cx += char_width + spacing;
        }
    }

    /// 计算字符串的像素宽度
    pub fn measure_text(&self, text: &str, font: &Font16x16) -> i32 {
        text.chars().count() as i32 * font.char_width() as i32
    }

    /// 计算带间距的字符串像素宽度
    pub fn measure_text_spaced(&self, text: &str, font: &Font16x16, spacing: i32) -> i32 {
        let count = text.chars().count() as i32;
        if count == 0 {
            0
        } else {
            count * font.char_width() as i32 + (count - 1) * spacing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: usize = 100;
    const HEIGHT: usize = 100;

    fn create_buffer() -> [Color; WIDTH * HEIGHT] {
        [Color::BLACK; WIDTH * HEIGHT]
    }

    #[test]
    fn test_color_constants() {
        assert_eq!(Color::BLACK, Color::new(0, 0, 0));
        assert_eq!(Color::WHITE, Color::new(255, 255, 255));
        assert_eq!(Color::RED, Color::new(255, 0, 0));
        assert_eq!(Color::GREEN, Color::new(0, 255, 0));
        assert_eq!(Color::BLUE, Color::new(0, 0, 255));
    }

    #[test]
    fn test_framebuffer_new() {
        let mut buffer = create_buffer();
        let fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        assert_eq!(fb.width(), WIDTH);
        assert_eq!(fb.height(), HEIGHT);
        assert_eq!(fb.buffer_len(), WIDTH * HEIGHT);
    }

    #[test]
    fn test_clear() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.clear(Color::RED);
        for pixel in fb.buffer().iter() {
            assert_eq!(*pixel, Color::RED);
        }
    }

    #[test]
    fn test_draw_pixel() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        
        fb.draw_pixel(10, 20, Color::GREEN);
        assert_eq!(fb.get_pixel(10, 20), Some(Color::GREEN));
        
        fb.draw_pixel(-1, 0, Color::RED);
        fb.draw_pixel(WIDTH as i32, 0, Color::RED);
        fb.draw_pixel(0, HEIGHT as i32, Color::RED);
        fb.draw_pixel(0, -1, Color::RED);
    }

    #[test]
    fn test_get_pixel_out_of_bounds() {
        let mut buffer = create_buffer();
        let fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        assert_eq!(fb.get_pixel(-1, 0), None);
        assert_eq!(fb.get_pixel(WIDTH as i32, 0), None);
        assert_eq!(fb.get_pixel(0, -1), None);
        assert_eq!(fb.get_pixel(0, HEIGHT as i32), None);
    }

    #[test]
    fn test_draw_line_horizontal() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line(0, 50, 99, 50, Color::BLUE);
        for x in 0..100 {
            assert_eq!(fb.get_pixel(x, 50), Some(Color::BLUE));
        }
    }

    #[test]
    fn test_draw_line_vertical() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line(50, 0, 50, 99, Color::BLUE);
        for y in 0..100 {
            assert_eq!(fb.get_pixel(50, y), Some(Color::BLUE));
        }
    }

    #[test]
    fn test_draw_line_diagonal() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line(0, 0, 99, 99, Color::WHITE);
        for i in 0..100 {
            assert_eq!(fb.get_pixel(i, i), Some(Color::WHITE));
        }
    }

    #[test]
    fn test_draw_rect() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_rect(10, 10, 20, 30, Color::YELLOW);
        
        for x in 10..30 {
            assert_eq!(fb.get_pixel(x, 10), Some(Color::YELLOW));
            assert_eq!(fb.get_pixel(x, 39), Some(Color::YELLOW));
        }
        for y in 10..40 {
            assert_eq!(fb.get_pixel(10, y), Some(Color::YELLOW));
            assert_eq!(fb.get_pixel(29, y), Some(Color::YELLOW));
        }
    }

    #[test]
    fn test_fill_rect() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.fill_rect(10, 10, 20, 30, Color::CYAN);
        
        for y in 10..40 {
            for x in 10..30 {
                assert_eq!(fb.get_pixel(x, y), Some(Color::CYAN));
            }
        }
    }

    #[test]
    fn test_draw_circle() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_circle(50, 50, 10, Color::MAGENTA);
        
        assert_eq!(fb.get_pixel(50, 60), Some(Color::MAGENTA));
        assert_eq!(fb.get_pixel(50, 40), Some(Color::MAGENTA));
        assert_eq!(fb.get_pixel(60, 50), Some(Color::MAGENTA));
        assert_eq!(fb.get_pixel(40, 50), Some(Color::MAGENTA));
    }

    #[test]
    fn test_fill_circle() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.fill_circle(50, 50, 2, Color::WHITE);
        
        for y in 48..53 {
            for x in 48..53 {
                let dx = x - 50;
                let dy = y - 50;
                let dist = dx * dx + dy * dy;
                if dist <= 4 {
                    assert_eq!(fb.get_pixel(x, y), Some(Color::WHITE));
                }
            }
        }
    }

    #[test]
    fn test_color_blend() {
        let fg = Color::WHITE;
        let bg = Color::BLACK;
        let blended = fg.blend(bg, 0.5);
        assert_eq!(blended.r, 127);
        assert_eq!(blended.g, 127);
        assert_eq!(blended.b, 127);
    }

    #[test]
    fn test_color_blend_full_alpha() {
        let fg = Color::RED;
        let bg = Color::BLUE;
        let blended = fg.blend(bg, 1.0);
        assert_eq!(blended, Color::RED);
    }

    #[test]
    fn test_color_blend_zero_alpha() {
        let fg = Color::RED;
        let bg = Color::BLUE;
        let blended = fg.blend(bg, 0.0);
        assert_eq!(blended, Color::BLUE);
    }

    #[test]
    fn test_color_lerp() {
        let a = Color::BLACK;
        let b = Color::WHITE;
        let mid = a.lerp(b, 0.5);
        assert_eq!(mid.r, 127);
        assert_eq!(mid.g, 127);
        assert_eq!(mid.b, 127);
    }

    #[test]
    fn test_draw_line_aa_single_pixel() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line_aa(50, 50, 50, 50, Color::WHITE);
        assert_eq!(fb.get_pixel(50, 50), Some(Color::WHITE));
    }

    #[test]
    fn test_draw_line_aa_horizontal() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line_aa(10, 50, 90, 50, Color::WHITE);
        for x in 10..91 {
            assert_ne!(fb.get_pixel(x, 50), Some(Color::BLACK));
        }
    }

    #[test]
    fn test_draw_line_aa_vertical() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line_aa(50, 10, 50, 90, Color::WHITE);
        for y in 10..91 {
            assert_ne!(fb.get_pixel(50, y), Some(Color::BLACK));
        }
    }

    #[test]
    fn test_draw_line_aa_diagonal() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line_aa(10, 10, 90, 90, Color::WHITE);
        for i in 10..91 {
            let c = fb.get_pixel(i, i);
            assert!(c.is_some());
            assert_ne!(c.unwrap(), Color::BLACK);
        }
    }

    #[test]
    fn test_draw_line_aa_antialiasing_effect() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        fb.draw_line_aa(10, 10, 90, 30, Color::WHITE);
        
        let center_y = fb.get_pixel(50, 20);
        let above_y = fb.get_pixel(50, 19);
        let below_y = fb.get_pixel(50, 21);
        
        assert!(center_y.is_some());
        let center = center_y.unwrap();
        assert!(center.r > 0);
        
        if above_y.is_some() && below_y.is_some() {
            let above = above_y.unwrap();
            let below = below_y.unwrap();
            assert!(above.r > 0 || below.r > 0);
        }
    }

    #[test]
    fn test_glyph_pixel_at() {
        let glyph = Glyph16x16::empty();
        assert!(!glyph.pixel_at(0, 0));
        assert!(!glyph.pixel_at(15, 15));
        assert!(!glyph.pixel_at(16, 0));
        assert!(!glyph.pixel_at(0, 16));
    }

    #[test]
    fn test_font_get_glyph() {
        let font = example_font::font();
        assert!(font.get_glyph('中').is_some());
        assert!(font.get_glyph('文').is_some());
        assert!(font.get_glyph('化').is_some());
        assert!(font.get_glyph('世').is_some());
        assert!(font.get_glyph('界').is_some());
        assert!(font.get_glyph('不存在').is_none());
        assert!(font.get_glyph('A').is_some());
    }

    #[test]
    fn test_font_dimensions() {
        let font = example_font::font();
        assert_eq!(font.char_width(), 16);
        assert_eq!(font.char_height(), 16);
    }

    #[test]
    fn test_draw_char() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        let font = example_font::font();
        
        fb.draw_char(10, 10, '中', Color::WHITE, &font);
        
        let mut has_pixels = false;
        for y in 0..16 {
            for x in 0..16 {
                if fb.get_pixel(10 + x, 10 + y) == Some(Color::WHITE) {
                    has_pixels = true;
                    break;
                }
            }
            if has_pixels {
                break;
            }
        }
        assert!(has_pixels);
    }

    #[test]
    fn test_draw_char_missing() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        let font = example_font::font();
        
        fb.clear(Color::BLACK);
        fb.draw_char(10, 10, '无', Color::WHITE, &font);
        
        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(fb.get_pixel(10 + x, 10 + y), Some(Color::BLACK));
            }
        }
    }

    #[test]
    fn test_draw_text() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        let font = example_font::font();
        
        fb.draw_text(10, 10, "中文", Color::WHITE, &font);
        
        let mut has_pixels = false;
        for y in 0..16 {
            for x in 0..32 {
                if fb.get_pixel(10 + x, 10 + y) == Some(Color::WHITE) {
                    has_pixels = true;
                    break;
                }
            }
            if has_pixels {
                break;
            }
        }
        assert!(has_pixels);
    }

    #[test]
    fn test_draw_text_spaced() {
        let mut buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        let font = example_font::font();
        
        fb.draw_text_spaced(10, 10, "中文", Color::WHITE, &font, 4);
        
        let mut has_pixels = false;
        for y in 0..16 {
            for x in 0..36 {
                if fb.get_pixel(10 + x, 10 + y) == Some(Color::WHITE) {
                    has_pixels = true;
                    break;
                }
            }
            if has_pixels {
                break;
            }
        }
        assert!(has_pixels);
    }

    #[test]
    fn test_measure_text() {
        let buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        let font = example_font::font();
        
        assert_eq!(fb.measure_text("", &font), 0);
        assert_eq!(fb.measure_text("中", &font), 16);
        assert_eq!(fb.measure_text("中文", &font), 32);
        assert_eq!(fb.measure_text("中文R", &font), 48);
    }

    #[test]
    fn test_measure_text_spaced() {
        let buffer = create_buffer();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);
        let font = example_font::font();
        
        assert_eq!(fb.measure_text_spaced("", &font, 4), 0);
        assert_eq!(fb.measure_text_spaced("中", &font, 4), 16);
        assert_eq!(fb.measure_text_spaced("中文", &font, 4), 36);
        assert_eq!(fb.measure_text_spaced("中文R", &font, 4), 56);
    }
}
