use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 800;

#[derive(Clone, Copy)]
pub struct ScreenPoint {
    pub x: usize,
    pub y: usize,
    pub z: f64
}
impl ScreenPoint {
    pub fn new(x: usize, y: usize, z: f64) -> Self {
        Self {x, y, z}
    }

    pub fn add(self, p: ScreenPoint) -> ScreenPoint {
        ScreenPoint { x: self.x + p.x, y: self.y + p.y, z: self.z + p.z }
    }

    // pub fn negative(self) -> ScreenPoint {
        // ScreenPoint { x: -self.x, y: -self.y, z: -self.z }
    // }
}

#[derive(Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64
}
impl Point {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self {x, y, z}
    }
}

pub struct ScreenTriangle {
    points: Vec<ScreenPoint>,
    color: u32
}
impl ScreenTriangle {
    pub fn new(v0: ScreenPoint, v1: ScreenPoint, v2: ScreenPoint, color: u32) -> Self {
        Self {
            points: vec![v0, v1, v2],
            color
        }
    }
}

pub struct Triangle {
    points: Vec<Point>,
    color: u32
}
impl Triangle {
    pub fn new(v0: Point, v1: Point, v2: Point, color: u32) -> Self {
        Self {
            points: vec![v0, v1, v2],
            color
        }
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
        if p.x >= self.width || p.y >= self.height { return; }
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

    pub fn draw_triangle(&mut self, tri: ScreenTriangle) {
        let min_x = tri.points[0].x.min(tri.points[1].x).min(tri.points[2].x);
        let max_x = tri.points[0].x.max(tri.points[1].x).max(tri.points[2].x);

        let min_y = tri.points[0].y.min(tri.points[1].y).min(tri.points[2].y);
        let max_y = tri.points[0].y.max(tri.points[1].y).max(tri.points[2].y);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let mut draw: bool = true;
                for i in 0..3 {
                    let start_point = tri.points[i];
                    let end_point: ScreenPoint;
                    if i == 2 {
                        end_point = tri.points[0];
                    } else {
                        end_point = tri.points[i+1];
                    }

                    
                    if !self.edge_check(start_point.x as i64, start_point.y as i64, 
                        end_point.x as i64, end_point.y as i64, 
                        x as i64, y as i64) 
                    {
                        draw = false;
                    }
                }

                if draw {
                    self.write_pixel(tri.color, ScreenPoint::new(x, y, tri.points[0].z));
                }
            }
        }
    }

    pub fn edge_check(&self, startx: i64, starty: i64, endx: i64, endy: i64, pointx: i64, pointy: i64) -> bool {
        let x = endx - startx; 
        let y = endy - starty;

        let px = pointx - startx;
        let py = pointy - starty;

        let cross = x*py - y*px;
        if cross >= 0 {
            return true;
        } else {
            return false;
        }
    }
}

fn main() {

    let triangles: Vec<Triangle> = vec![
       Triangle::new(
            Point::new(0.5, 0.5, 1.0),
            Point::new(0.5, -0.5, 1.0),
            Point::new(-0.5, -0.5, 1.0),
            0x00FF0000,
        ) 
        // vec![Point {x: 0.5, y: -0.5, z: 1.0}, Point {x: -0.5, y: -0.5, z: 1.0}],
        // vec![Point {x: -0.5, y: -0.5, z: 1.0}, Point {x: -0.5, y: 0.5, z: 1.0}],
        // vec![Point {x: -0.5, y: 0.5, z: 1.0}, Point {x: 0.5, y: 0.5, z: 1.0}],

        // vec![Point {x: 0.5, y: 0.5, z: 1.5}, Point {x: 0.5, y: -0.5, z: 1.5}],
        // vec![Point {x: 0.5, y: -0.5, z: 1.5}, Point {x: -0.5, y: -0.5, z: 1.5}],
        // vec![Point {x: -0.5, y: -0.5, z: 1.5}, Point {x: -0.5, y: 0.5, z: 1.5}],
        // vec![Point {x: -0.5, y: 0.5, z: 1.5}, Point {x: 0.5, y: 0.5, z: 1.5}],

        // vec![Point {x: 0.5, y: 0.5, z: 1.0}, Point {x: 0.5, y: 0.5, z: 1.5}],
        // vec![Point {x: 0.5, y: -0.5, z: 1.0}, Point {x: 0.5, y: -0.5, z: 1.5}],
        // vec![Point {x: -0.5, y: -0.5, z: 1.0}, Point {x: -0.5, y: -0.5, z: 1.5}],
        // vec![Point {x: -0.5, y: 0.5, z: 1.0}, Point {x: -0.5, y: 0.5, z: 1.5}],
    ];


    let mut s = Screen::new(WIDTH, HEIGHT);

    let mut frame: usize = 0;

    while s.window.is_open() {
        s.clear();
        for triangle in &triangles {
            s.draw_triangle(triangle_to_screen(&project_triangle(triangle)));
        }

        s.render();
        
        frame += 1;
    }
}

// -1..1 -> screen coords
pub fn point_to_screen(p: Point) -> ScreenPoint {
    ScreenPoint::new(
        (WIDTH as f64 * (p.x + 1.0) / 2.0) as usize - 1,
        (HEIGHT as f64 * (1.0 - p.y) / 2.0) as usize - 1,
        p.z
    )
}

pub fn triangle_to_screen(tri: &Triangle) -> ScreenTriangle {
    ScreenTriangle::new(point_to_screen(tri.points[0]), point_to_screen(tri.points[1]), point_to_screen(tri.points[2]), tri.color)
}

pub fn project(v: Point) -> Point {
    return Point::new(v.x / v.z, v.y / v.z, v.z);
}

pub fn project_triangle(t: &Triangle) -> Triangle {
    Triangle::new(
        Point::new(t.points[0].x / t.points[0].z, t.points[0].y / t.points[0].z, t.points[0].z),
        Point::new(t.points[1].x / t.points[1].z, t.points[1].y / t.points[1].z, t.points[1].z),
        Point::new(t.points[2].x / t.points[2].z, t.points[2].y / t.points[2].z, t.points[2].z),
        t.color
    )
}