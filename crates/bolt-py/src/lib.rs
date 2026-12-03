use pyo3::prelude::*;


#[pyfunction]
fn hello() -> String {
    String::from("Hello, world!")
}

#[pymodule]
mod _core {
    #[pymodule_export]
    use super::hello;
}