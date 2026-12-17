//! GPUI Paper workspace. The Python backend still owns saved papers, studies,
//! and reports. This module owns the shelf and the library projection the
//! native panel renders.
mod abstract_text;
mod related;
mod paper_notes;
mod paper_ask;
mod library_files;
mod html_place;
mod html_prepare;
mod html_reading;
mod result_index;
mod research_record;
mod data_query;
mod source_report;
mod html_article;
mod html_source;
mod html_page;
mod pdf_page;
mod reader_place;
mod pdf_select;
mod matrix_correction;
mod numeric_entry;
mod numeric_layout;
mod docling_runtime;
mod figure_source;
mod report_text;
mod import_groups;
mod matrix_grid;
mod fisher;
mod pcgym;
mod pcgym_env;
mod app_object;
pub(crate) mod pcgym_run;
mod model;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod view;

#[cfg(all(feature = "native", not(target_family = "wasm")))]
pub(crate) use model::{open_link, CompareDraft, PaperLink};
#[cfg(all(feature = "native", not(target_family = "wasm")))]
pub(crate) use view::{OntologyCitation, PaperDestination, PaperSplitPersist, PaperWorkspace, ReturnToOntology};
