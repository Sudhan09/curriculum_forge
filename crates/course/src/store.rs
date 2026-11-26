//! The course folder's storage: the only place course reads files.

use std::fs;
use std::path::Path;

use crate::{CourseError, data_error};

pub(crate) fn read_text(file: &Path) -> Result<String, CourseError> {
    fs::read_to_string(file).map_err(|e| data_error(file, e.to_string()))
}
