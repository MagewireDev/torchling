use pyo3::prelude::*;

#[pyclass]
struct Tensor {
    data: Vec<f32>,
    shape: Vec<i32>
}

#[pymethods]
impl Tensor {
    #[new]
    pub fn new(data: Vec<f32>, shape: Vec<i32>) -> Self {
        Self { data, shape}
    }

    #[getter]
    pub fn get_data(&self) -> Vec<f32> {
        self.data.clone()
    }

    #[getter]
    pub fn get_shape(&self) -> Vec<i32> {
        self.shape.clone()
    }
}


/// A Python module implemented in Rust. The name of this function must match
/// the `lib.name` setting in the `Cargo.toml`, else Python will not be able to
/// import the module.
#[pymodule]
mod torchling {
    #[pymodule_export]
    use super::Tensor;
}
