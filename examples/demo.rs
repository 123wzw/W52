use embedded_graphics::{Color, Framebuffer, example_font};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

fn main() {
    let mut buffer = [Color::BLACK; WIDTH * HEIGHT];
    let mut fb = Framebuffer::new(WIDTH, HEIGHT, &mut buffer);

    fb.clear(Color::BLACK);

    fb.draw_line(10, 10, 100, 10, Color::RED);

    fb.draw_rect(50, 50, 80, 40, Color::GREEN);

    fb.fill_rect(160, 50, 80, 40, Color::BLUE);

    fb.draw_circle(80, 150, 30, Color::YELLOW);

    fb.fill_circle(220, 150, 30, Color::MAGENTA);

    fb.draw_line(0, 200, 319, 239, Color::CYAN);

    fb.draw_line_aa(10, 120, 300, 120, Color::WHITE);

    fb.draw_line_aa(10, 140, 300, 180, Color::WHITE);

    fb.draw_line_aa(10, 200, 300, 220, Color::WHITE);

    let font = example_font::font();
    fb.draw_text(10, 10, "中", Color::WHITE, &font);
    fb.draw_text(30, 10, "文", Color::YELLOW, &font);
    fb.draw_text(50, 10, "化", Color::CYAN, &font);

    fb.draw_text_spaced(10, 40, "中文", Color::WHITE, &font, 4);

    fb.draw_text(10, 70, "世界", Color::GREEN, &font);

    println!("Framebuffer size: {} x {}", fb.width(), fb.height());
    println!("Pixel (50, 50) color: {:?}", fb.get_pixel(50, 50));
    println!("Pixel (160, 50) color: {:?}", fb.get_pixel(160, 50));
    println!("Pixel (80, 150) color: {:?}", fb.get_pixel(80, 150));
    println!("Pixel (220, 150) color: {:?}", fb.get_pixel(220, 150));
    println!("Pixel (150, 140) color: {:?}", fb.get_pixel(150, 140));
    println!("Pixel (150, 141) color: {:?}", fb.get_pixel(150, 141));
    println!("Pixel (150, 139) color: {:?}", fb.get_pixel(150, 139));
    
    let text_width = fb.measure_text("中文", &font);
    println!("Text '中文' width: {} pixels", text_width);
    
    let text_width_spaced = fb.measure_text_spaced("中文", &font, 4);
    println!("Text '中文' width (with 4px spacing): {} pixels", text_width_spaced);
}
