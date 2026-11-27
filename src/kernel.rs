use nalgebra::{DMatrix, Matrix3};

pub const KERNEL_SHARPEN: Matrix3<f32> = Matrix3::from_array_storage(nalgebra::ArrayStorage([
    [0.0, -1.0, 0.0],
    [-1.0, 5.0, -1.0],
    [0.0, -1.0, 0.0],
]));

pub const KERNEL_MEAN: Matrix3<f32> = Matrix3::from_array_storage(nalgebra::ArrayStorage([
    [1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
]));

pub const KERNEL_SHARPENING: Matrix3<f32> = Matrix3::from_array_storage(nalgebra::ArrayStorage([
    [0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0],
]));

pub const KERNEL_BOX_BLUR: Matrix3<f32> = Matrix3::from_array_storage(nalgebra::ArrayStorage([
    [1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
    [1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
    [1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
]));

pub const KERNEL_SOBEL: Matrix3<f32> = Matrix3::from_array_storage(nalgebra::ArrayStorage([
    [1.0, 0.0, -1.0],
    [2.0, 0.0, -2.0],
    [1.0, 0.0, -1.0],
]));

pub fn pad_matrix(matrix: DMatrix<f32>, padding: (usize, usize)) -> DMatrix<f32> {
    let (r, c) = matrix.shape();
    matrix
        .insert_rows(0, padding.0, 0.0)
        .insert_rows(r + padding.0, padding.0, 0.0)
        .insert_columns(0, padding.0, 0.0)
        .insert_columns(c + padding.1, padding.0, 0.0)
}

pub fn apply_kernel(image: DMatrix<f32>, kernel: Matrix3<f32>) -> DMatrix<f32> {
    let (image_r, image_c) = image.shape();
    let (kernel_r, kernel_c) = kernel.shape();
    let (stride_r, stride_c) = (1, 1);

    let padding = (
        ((image_r - 1) * stride_r + kernel_r - image_r) / 2,
        ((image_c - 1) * stride_c + kernel_c - image_c) / 2,
    );

    let padded_image = pad_matrix(image, padding);
    let mut result = DMatrix::zeros(image_r, image_c);

    for r in 0..image_r {
        for c in 0..image_c {
            let mut sum = 0.0;
            for i in 0..kernel_r {
                for j in 0..kernel_c {
                    sum += padded_image[(r + i, c + j)] * kernel[(i, j)];
                }
            }
            result[(r, c)] = sum;
        }
    }

    result
}

pub fn edge_detection(image: DMatrix<f32>) -> DMatrix<f32> {
    let gx = apply_kernel(image.clone(), KERNEL_SOBEL);
    let gy = apply_kernel(image.clone(), KERNEL_SOBEL.transpose());

    let (r, c) = image.shape();
    let mut gradient = DMatrix::zeros(r, c);

    for i in 0..r {
        for j in 0..c {
            gradient[(i,j)] = (gx[(i,j)] * gx[(i,j)] + gy[(i, j)] * gy[(i,j)]).sqrt();
        }
    }

    gradient
}
