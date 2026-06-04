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
        
        draw_line(0x00FF0000, 1.0, 0.5, 0.5, -1.0, &mut buffer);
        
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
    buf[p.y*WIDTH + p.x] = color;
}

// -1..1 -> screen coords
pub fn screen(x: f64, y: f64) -> Point {
    Point::new(
    (WIDTH as f64 * (x + 1.0) / 2.0) as usize - 1,
    (HEIGHT as f64 * (1.0 - y) / 2.0) as usize - 1,
    )
}

pub fn draw_line(color: u32, x_start: f64, y_start: f64, x_end: f64, y_end: f64, buf: &mut Vec<u32>) {
    let start = screen(x_start, y_start);
    let end = screen(x_end, y_end);

    let dx = ((end.x as i64) - (start.x as i64)).abs();
    let dy = -(((end.y as i64) - (start.y as i64)).abs());

    let sx: i64;
    let sy: i64;


    if start.x < end.x {
        sx = 1;
    } else {
        sx = -1;
    }

    if start.y < end.y {
        sy = 1;
    } else {
        sy = -1;
    }

    let mut err = dx + dy;

    let mut x = start.x;
    let mut y = start.y;

    loop {
        write_pixel(color, Point::new(x, y), buf);

        let e = 2*err;

        if e >= dy {
            if x == end.x {break;}
            err += dy;
            x = ((x as i64) + sx) as usize;
        }

        if e <= dx {
            if y == end.y {break;}
            err += dx;
            y = ((y as i64) + sy) as usize;
        }
    }
}