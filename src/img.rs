use image::{GrayImage, Luma};
use nalgebra::DMatrix;

pub fn image_to_matrix(path: &str) -> DMatrix<f32> {
    let img = image::open(path).expect("Failed to open image").to_luma8();
    let (w, h) = img.dimensions();
    let data: Vec<f32> = img.into_raw().into_iter().map(|p| p as f32).collect();
    DMatrix::from_row_slice(h as usize, w as usize, &data)
}

pub fn matrix_to_image(matrix: DMatrix<f32>, path: &str) {
    let (h, w) = matrix.shape();
    let mut img = GrayImage::new(w as u32, h as u32);

    for (x, y, px) in img.enumerate_pixels_mut() {
        let v = matrix[(y as usize, x as usize)].clamp(0.0, 255.0).round() as u8;
        *px = Luma([v]);
    }
    img.save(path).expect("Failed to save image");
}
