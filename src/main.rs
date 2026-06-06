use std::io::SeekFrom::Start;

use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 800;

pub struct ScreenPoint {
    pub x: usize,
    pub y: usize
}
impl ScreenPoint {
    pub fn new(x: usize, y: usize) -> Self {
        Self {x, y}
    }
}

pub struct Point {
    pub x: f64,
    pub y: f64
}
impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self {x, y}
    }
}

#[derive(Clone, Copy)]
pub struct Vector3f {
    pub x: f64,
    pub y: f64,
    pub z: f64
}
impl Vector3f {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self {x, y, z}
    }
}



fn main() {

    let lines: Vec<Vec<Vector3f>> = vec![
        vec![Vector3f {x: 0.5, y: 0.5, z: 1.0}, Vector3f {x: 0.5, y: -0.5, z: 1.0}],
        vec![Vector3f {x: 0.5, y: -0.5, z: 1.0}, Vector3f {x: -0.5, y: -0.5, z: 1.0}],
        vec![Vector3f {x: -0.5, y: -0.5, z: 1.0}, Vector3f {x: -0.5, y: 0.5, z: 1.0}],
        vec![Vector3f {x: -0.5, y: 0.5, z: 1.0}, Vector3f {x: 0.5, y: 0.5, z: 1.0}],

        vec![Vector3f {x: 0.5, y: 0.5, z: 1.5}, Vector3f {x: 0.5, y: -0.5, z: 1.5}],
        vec![Vector3f {x: 0.5, y: -0.5, z: 1.5}, Vector3f {x: -0.5, y: -0.5, z: 1.5}],
        vec![Vector3f {x: -0.5, y: -0.5, z: 1.5}, Vector3f {x: -0.5, y: 0.5, z: 1.5}],
        vec![Vector3f {x: -0.5, y: 0.5, z: 1.5}, Vector3f {x: 0.5, y: 0.5, z: 1.5}],

        vec![Vector3f {x: 0.5, y: 0.5, z: 1.0}, Vector3f {x: 0.5, y: 0.5, z: 1.5}],
        vec![Vector3f {x: 0.5, y: -0.5, z: 1.0}, Vector3f {x: 0.5, y: -0.5, z: 1.5}],
        vec![Vector3f {x: -0.5, y: -0.5, z: 1.0}, Vector3f {x: -0.5, y: -0.5, z: 1.5}],
        vec![Vector3f {x: -0.5, y: 0.5, z: 1.0}, Vector3f {x: -0.5, y: 0.5, z: 1.5}],
    ];

    let mut window = Window::new("rendrr", WIDTH, HEIGHT, WindowOptions::default()).unwrap();

    let size= window.get_size();

    let mut buffer = vec![0u32; size.0 * size.1];

    let mut frame: usize = 0;

    while window.is_open() {
        buffer.fill(0);
        for line in &lines {
            let mut start = line[0];
            let mut end = line[1];

            start.x = start.x - 0.4 + (frame as f64) / 1000.0;
            end.x = end.x - 0.4 + (frame as f64) / 1000.0;

            draw_line(0x00FF0000, screen(project(start)), screen(project(end)), &mut buffer);
        }
        write_pixel(0x00FF0000, screen(Point::new(0.0, 0.0)), &mut buffer);
        
        
        
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .unwrap();

        frame += 1;
    }
}

pub fn write_pixel(color: u32, p: ScreenPoint, buf: &mut Vec<u32>) {
    if p.x > WIDTH || p.y > HEIGHT { return; }
    buf[p.y*WIDTH + p.x] = color;
}

// -1..1 -> screen coords
pub fn screen(p: Point) -> ScreenPoint {
    ScreenPoint::new(
    (WIDTH as f64 * (p.x + 1.0) / 2.0) as usize - 1,
    (HEIGHT as f64 * (1.0 - p.y) / 2.0) as usize - 1,
    )
}

pub fn project(v: Vector3f) -> Point {
    return Point::new(v.x / v.z, v.y / v.z);
}

pub fn draw_line(color: u32, start: ScreenPoint, end: ScreenPoint, buf: &mut Vec<u32>) {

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
        write_pixel(color, ScreenPoint::new(x, y), buf);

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