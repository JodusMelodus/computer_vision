use minifb::{Key, Window, WindowOptions};
use nokhwa::{
    Camera,
    pixel_format::RgbFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
};

fn main() {
    let format = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    let mut cam = Camera::new(CameraIndex::Index(0), format).unwrap();
    cam.open_stream().unwrap();

    let res = cam.resolution();
    let (w, h) = (res.width() as usize, res.height() as usize);

    let mut window = Window::new("cam", w, h, WindowOptions::default()).unwrap();
    let mut buf = vec![0u32; w * h];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let frame = cam.frame().unwrap();
        let rgb = frame.decode_image::<RgbFormat>().unwrap();
        let raw = rgb.as_raw();

        for i in 0..w * h {
            let (r, g, b) = (
                raw[i * 3] as u32,
                raw[i * 3 + 1] as u32,
                raw[i * 3 + 2] as u32,
            );
            buf[i] = (r << 16) | (g << 8) | b;
        }

        window.update_with_buffer(&buf, w, h).unwrap();
    }
}
