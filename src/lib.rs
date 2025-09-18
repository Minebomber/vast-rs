//! A Rust implementation of the VAST 4.3 (Video Ad Serving Template) specification.
//!
//! This crate provides types and serialization/deserialization functionality for working
//! with VAST 4.3 XML documents, which are used in digital video advertising.
//!
//! # Example
//! ```ignore
//! use vast_rs::v4_3::Vast;
//!
//! let vast_xml = r#"<VAST version="4.3"></VAST>"#;
//! let vast: Vast = vast_rs::from_str(vast_xml)?;
//!
//! let xml_output = vast_rs::to_string(&vast)?;
//! ```

pub mod v4_3;

pub use v4_3::*;

/// Serialize a VAST structure to an XML string.
///
/// # Example
/// ```ignore
/// let vast = Vast { ... };
/// let xml = vast_rs::to_string(&vast)?;
/// ```
pub fn to_string<T: hard_xml::XmlWrite>(value: &T) -> hard_xml::XmlResult<String> {
    T::to_string(value)
}

/// Deserialize a VAST structure from an XML string.
///
/// # Example
/// ```ignore
/// let xml = "<VAST version=\"4.3\">...</VAST>";
/// let vast: Vast = vast_rs::from_str(xml)?;
/// ```
pub fn from_str<'a, T: hard_xml::XmlRead<'a>>(s: &'a str) -> hard_xml::XmlResult<T> {
    T::from_str(s)
}
