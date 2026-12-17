/// Domain entities and value objects.
pub mod entities;
/// Length rules the CV's bounded columns impose on a write.
pub mod validation;
pub use entities::{CVInfo, Education, Experience, HighlightedProject, Project, Screenshot};
