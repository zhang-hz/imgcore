#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod errors;
pub mod format;
pub mod reader;
pub mod registry;
pub mod schema;
pub mod time;
pub mod writer;

pub use errors::{IoError, IoResult};
pub use format::FormatDetector;
pub use reader::ImageReader;
pub use registry::CodecRegistry;
pub use writer::ImageWriter;

pub mod readers;
pub mod writers;
pub mod metadata;
