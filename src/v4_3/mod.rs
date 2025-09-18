//! VAST 4.3 (Video Ad Serving Template) implementation
//!
//! This module provides a complete implementation of the IAB Tech Lab's VAST 4.3 specification,
//! which is used for serving video advertisements in a standardized XML format.

// Core modules
pub mod ad;
pub mod ad_parameters;
pub mod category;
pub mod companion;
pub mod creative;
pub mod error;
pub mod extensions;
pub mod icons;
pub mod inline;
pub mod linear;
pub mod media_file;
pub mod non_linear;
pub mod pricing;
pub mod tracking;
pub mod universal_ad_id;
pub mod vast;
pub mod verification;
pub mod viewable_impression;
pub mod wrapper;

// Re-export main types
pub use ad::{Ad, AdType};
pub use companion::{CompanionAd, CompanionAds};
pub use creative::{Creative, Creatives};
pub use error::VastError;
pub use extensions::{Extension, Extensions};
pub use inline::InLine;
pub use linear::Linear;
pub use media_file::{DeliveryType, MediaFile, MediaFiles};
pub use non_linear::{NonLinear, NonLinearAds};
pub use tracking::{Tracking, TrackingEvent, TrackingEvents};
pub use vast::Vast;
pub use verification::{AdVerifications, Verification};
pub use wrapper::Wrapper;

// Common types module for shared structures
pub mod common;
pub use common::*;

