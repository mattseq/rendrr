use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 800;

pub struct ScreenPoint {
    pub x: usize,
    pub y: usize,
    pub z: f64
}
impl ScreenPoint {
    pub fn new(x: usize, y: usize, z: f64) -> Self {
        Self {x, y, z}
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

pub struct Screen {
    pub window: Window,
    pub frame_buffer: Vec<u32>,
    pub z_buffer: Vec<f64>,
    pub width: usize,
    pub height: usize
}
impl Screen {
    pub fn new(width: usize, height: usize) -> Self {
        let window = Window::new("rendrr", width, height, WindowOptions::default()).unwrap();
       
        let size= window.get_size();
        let buffer = vec![0u32; size.0 * size.1];

        Self {
            window,
            frame_buffer: buffer,
            z_buffer: vec![1000.0; size.0 * size.1],
            width,
            height
        }
    }
    
    pub fn clear(&mut self) {
        self.frame_buffer.fill(0);
        self.z_buffer.fill(1000.0);
    }
    
    pub fn render(&mut self) {
        self.window
            .update_with_buffer(&self.frame_buffer, self.width, self.height)
            .unwrap();
    }

    pub fn write_pixel(&mut self, color: u32, p: ScreenPoint) {
        if p.x > self.width || p.y > self.height { return; }
        if self.z_buffer[p.y*self.width + p.x] < p.z {
            return;
        } else {
            self.z_buffer[p.y*self.width + p.x] = p.z
        }
        self.frame_buffer[p.y*self.width + p.x] = color;
    }
    
    pub fn draw_line(&mut self, color: u32, start: ScreenPoint, end: ScreenPoint) {

        let dx = ((end.x as i64) - (start.x as i64)).abs();
        let dy = -(((end.y as i64) - (start.y as i64)).abs());
        let dz = end.z - start.z;
        let mz = dz / (dx as f64);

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
            self.write_pixel(color, ScreenPoint::new(x, y, start.z + mz * (x as f64) - (start.x as f64)));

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


    let mut s = Screen::new(WIDTH, HEIGHT);

    let mut frame: usize = 0;

    while s.window.is_open() {
        s.clear();
        for line in &lines {
            let mut start = line[0];
            let mut end = line[1];

            start.x = start.x - 0.4 + (frame as f64) / 1000.0;
            end.x = end.x - 0.4 + (frame as f64) / 1000.0;

            s.draw_line(0x00FF0000, screen(project(start)), screen(project(end)));
        }

        s.render();
        
        frame += 1;
    }
}

// -1..1 -> screen coords
pub fn screen(p: Vector3f) -> ScreenPoint {
    ScreenPoint::new(
        (WIDTH as f64 * (p.x + 1.0) / 2.0) as usize - 1,
        (HEIGHT as f64 * (1.0 - p.y) / 2.0) as usize - 1,
        p.z
    )
}

pub fn project(v: Vector3f) -> Vector3f {
    return Vector3f::new(v.x / v.z, v.y / v.z, v.z);
}