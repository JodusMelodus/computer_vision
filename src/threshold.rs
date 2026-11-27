use nalgebra::DMatrix;

pub trait Threshold {
    fn threshold_binary(&mut self, threshold: f32, max_value: f32);
    fn threshold_binary_inv(&mut self, threshold: f32, max_value: f32);
    fn threshold_trunc(&mut self, threshold: f32);
    fn threshold_to_zero(&mut self, threshold: f32);
    fn threshold_to_zero_inv(&mut self, threshold: f32);
}

impl Threshold for DMatrix<f32> {
    fn threshold_binary(&mut self, threshold: f32, max_value: f32) {
        self.iter_mut().for_each(|p| {
            *p = if *p > threshold { max_value } else { 0.0 };
        });
    }

    fn threshold_binary_inv(&mut self, threshold: f32, max_value: f32) {
        self.iter_mut().for_each(|p| {
            *p = if *p > threshold { 0.0 } else { max_value };
        });
    }

    fn threshold_trunc(&mut self, threshold: f32) {
        self.iter_mut()
            .for_each(|p| *p = if *p > threshold { threshold } else { *p });
    }

    fn threshold_to_zero(&mut self, threshold: f32) {
        self.iter_mut()
            .for_each(|p| *p = if *p > threshold { *p } else { 0.0 });
    }

    fn threshold_to_zero_inv(&mut self, threshold: f32) {
        self.iter_mut()
            .for_each(|p| *p = if *p > threshold { 0.0 } else { *p });
    }
}
