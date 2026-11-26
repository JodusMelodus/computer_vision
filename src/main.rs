use minifb::{Key, Window, WindowOptions};
use nokhwa::{
    Camera,
    pixel_format::RgbFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
};

use crate::{
    img::{image_to_matrix, matrix_to_image},
    kernel::{KERNEL_SHARPEN, apply_kernel},
};

pub mod img;
pub mod kernel;

trait Color {
    const RED: u32 = 0xFFFF0000;
    const GREEN: u32 = 0xFF00FF00;
    const BLUE: u32 = 0xFF0000FF;
    fn to_rgb(&self) -> (u8, u8, u8);
    fn from_rgb(r: u8, g: u8, b: u8) -> Self;
}

impl Color for u32 {
    fn to_rgb(&self) -> (u8, u8, u8) {
        (
            (self & 0x00FF0000 >> 16) as u8,
            (self & 0x0000FF00 >> 8) as u8,
            (self & 0x000000FF) as u8,
        )
    }

    fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        ((r as u32) << 16) | ((g as u32) << 8) | b as u32
    }
}

struct Buffer {
    buffer: Vec<u32>,
    _width: usize,
    _height: usize,
}

impl Buffer {
    pub fn gray_scale(&mut self) {
        for i in 0..self._width * self._height {
            let (r, g, b) = self.buffer[i].to_rgb();
            let avg = ((r as u32 + g as u32 + b as u32) / 3) as u8;
            self.buffer[i] = u32::from_rgb(avg, avg, avg);
        }
    }

    pub fn lr_avg(&mut self) {
        for i in 1..self._width * self._height - 1 {
            self.buffer[i] = ((self.buffer[i - 1] as u64 + self.buffer[i + 1] as u64) / 2) as u32;
        }
    }

    pub fn threshold(&mut self) {
        for i in 0..self._width * self._height {
            self.buffer[i] = if self.buffer[i] > 0x00FFFFFF / 2 {
                0xFFFFFFFF
            } else {
                0xFF000000
            };
        }
    }

    pub fn avg(&mut self) {
        let sum: u128 = self.buffer.iter().map(|v| *v as u128).sum();
        let avg = (sum / (self._width as u128 * self._height as u128)) as u32;
        self.buffer.fill(avg);
    }

    pub fn invert(&mut self) {
        for i in 0..self._width * self._height {
            self.buffer[i] = (0x00FFFFFF_u64 - self.buffer[i] as u64) as u32;
        }
    }

    pub fn half(&mut self) {
        for i in 0..self._width * self._height {
            self.buffer[i] /= 2;
        }
    }
}

fn main() {
    // let format = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    // let mut cam = Camera::new(CameraIndex::Index(0), format).unwrap();
    // cam.open_stream().unwrap();

    // let res = cam.resolution();
    // let (w, h) = (res.width() as usize, res.height() as usize);

    // let mut window = Window::new("cam", w, h, WindowOptions::default()).unwrap();

    // let mut buf = Buffer {
    //     buffer: vec![0u32; w * h],
    //     _height: h,
    //     _width: w,
    // };

    // while window.is_open() && !window.is_key_down(Key::Escape) {
    //     let frame = cam.frame().unwrap();
    //     let rgb = frame.decode_image::<RgbFormat>().unwrap();
    //     let raw = rgb.as_raw();

    //     for i in 0..w * h {
    //         let (r, g, b) = (raw[i * 3], raw[i * 3 + 1], raw[i * 3 + 2]);
    //         buf.buffer[i] = u32::from_rgb(r, g, b);
    //     }

    //     buf.threshold();
    //     buf.lr_avg();

    //     window.update_with_buffer(&buf.buffer, w, h).unwrap();
    // }

    let image = image_to_matrix("Testing\\Happy\\Happy-1.jpg");
    let result = apply_kernel(image, KERNEL_SHARPEN);
    matrix_to_image(result, "output.jpg");
}
