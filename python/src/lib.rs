#![feature(get_mut_unchecked)]

use std::sync::Arc;

use pyo3::{exceptions, prelude::*};

use erdos::{
    dataflow::OperatorConfig,
    node::{Node, NodeHandle, NodeId},
    Configuration, OperatorId,
};

// Private submodules
mod py_message;
mod py_operators;
mod py_stream;
mod py_timestamp;
mod py_internal;

use crate::py_message::PyMessage;
use crate::py_operators::{PyOneInOneOut, PyOneInTwoOut, PySink, PySource, PyTwoInOneOut};
use crate::py_stream::{
    PyExtractStream, PyIngestStream, PyLoopStream, PyOperatorStream, PyReadStream, PyStream,
    PyWriteStream,
};
use crate::py_timestamp::PyTimestamp;
use py_internal::_internal as py_internal_module;

#[pyclass]
struct PyNodeHandle {
    node_handle: Option<NodeHandle>,
}

#[pymethods]
impl PyNodeHandle {
    fn shutdown_node(&mut self, py: Python) -> PyResult<()> {
        py.allow_threads(|| match self.node_handle.take() {
            Some(node_handle) => node_handle
                .shutdown()
                .map_err(exceptions::PyException::new_err),
            None => Err(exceptions::PyException::new_err(
                "Unable to shut down; no Rust node handle available",
            )),
        })
    }
}

impl From<NodeHandle> for PyNodeHandle {
    fn from(node_handle: NodeHandle) -> Self {
        Self {
            node_handle: Some(node_handle),
        }
    }
}

#[pymodule]
fn erdos(py: Python, m: &PyModule) -> PyResult<()> {
    // preserve other submodule registrations here (if any)
    m.add_submodule(py_internal_module(py)?)?;
    Ok(())
}
