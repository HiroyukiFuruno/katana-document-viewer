#[path = "../viewer/image_surface_types.rs"]
mod image_surface_types;
pub use image_surface_types::*;
#[path = "../document_surface/pdf_outline_item.rs"]
mod pdf_outline_item;
pub use pdf_outline_item::*;
#[path = "../kdv_office_worker_runtime.rs"]
pub mod multi_format;
use multi_format::OfficeWorkerEntrypoint;

fn main() {
    std::process::exit(OfficeWorkerEntrypoint::run_from_env());
}

#[cfg(test)]
#[path = "kdv_office_worker/tests.rs"]
mod tests;
