use crate::{
    img::{image_to_matrix, matrix_to_image}, kernel::{
        KERNEL_BOX_BLUR, KERNEL_MEAN, KERNEL_SHARPENING, KERNEL_SOBEL, apply_kernel, edge_detection,
    }, threshold::Threshold,
};

pub mod img;
pub mod kernel;
pub mod threshold;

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

    let mut image = image_to_matrix("sudokudemo.png");
    image.threshold_binary(80.0, 255.0);
    matrix_to_image(image, "output.jpg");
}
