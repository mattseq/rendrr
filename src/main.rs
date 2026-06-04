use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 800;

pub struct Point {
    pub x: usize,
    pub y: usize
}
impl Point {
    pub fn new(x: usize, y: usize) -> Self {
        Self {x, y}
    }
}

fn main() {

    let mut window = Window::new("rendrr", WIDTH, HEIGHT, WindowOptions::default()).unwrap();

    let size = window.get_size();

    let mut buffer = vec![0u32; size.0 * size.1];

    while window.is_open() {
        
        // let p = Point::new(0.5, 0.5);
        write_pixel(0x00FF0000, screen(0.0, 0.0), &mut buffer);
        
        draw_line(0x00FF0000, -1.0, -1.0, 1.0, 1.0, &mut buffer);
        
        // write_pixel(0x00FF0000, 100, 100, &mut buffer);
        
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .unwrap();
    }
}

// pub fn write_pixel(color: u32, x: f64, y: f64, buf: &mut Vec<u32>) {
    // let raw_point = screen(x, y);
    // if raw_point.x > WIDTH || raw_point.y > HEIGHT { return; }
    // buf[raw_point.y*WIDTH + raw_point.x] = color;
// }

pub fn write_pixel(color: u32, p: Point, buf: &mut Vec<u32>) {
    if p.x > WIDTH || p.y > HEIGHT { return; }
    buf[p.y*WIDTH + p.x - 1] = color;
}

// -1..1 -> screen coords
pub fn screen(x: f64, y: f64) -> Point {
    Point::new(
    (WIDTH as f64 * (x + 1.0) / 2.0) as usize,
    (HEIGHT as f64 * (1.0 - y) / 2.0) as usize,
    )
}

pub fn draw_line(color: u32, x_start: f64, y_start: f64, x_end: f64, y_end: f64, buf: &mut Vec<u32>) {
    let start = screen(x_start, y_start);
    let end = screen(x_end, y_end);

    let dx = (end.x as i64) - (start.x as i64);
    let mut dy = (end.y as i64) - (start.y as i64);

    let mut yi: i64 = 1;
    if dy < 0 {
        yi = -1;
        dy = -dy;
    }

    let mut d = 2*dy - dx;
    let mut y = start.y;

    for x in start.x..end.x {
        write_pixel(color, Point::new(x, y), buf);

        // decide whether to increment y or not
        if d > 0 {
            y = ((y as i64) + yi) as usize;
            d = d + 2*(dy - dx)
        } else {
            d = d + 2*dy;
        }
    }

    // if dx != 0 {
        // let m = (dx as f64) / (dy as f64);
        // for i in 0..dx+1 {
            // let line_x = start.x + i 
// 
            // write_pixel(color, Point::new((start.x as f64) + (i as f64), (start.y as f64) + (i as f64)*m), buffer)
        // }
    // }
}