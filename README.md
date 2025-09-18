# vast-rs

A Rust implementation of the VAST 4.3 (Video Ad Serving Template) specification.

## Overview

This crate provides a complete implementation of the IAB Tech Lab's VAST 4.3 specification, which is used for serving video advertisements in a standardized XML format.

## Features

- **Complete VAST 4.3 support** - All major elements and attributes from the VAST 4.3 specification
- **XML Serialization/Deserialization** - Built on `hard-xml` for robust XML handling
- **Type-safe** - Leverages Rust's type system to ensure valid VAST documents
- **Well-documented** - All types include descriptions from the VAST specification

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
vast-rs = "0.1.0"
```

### Creating a VAST Document

```rust
use vast_rs::v4_3::*;

let mut vast = Vast::new();

// Create an inline ad
let inline = InLine {
    ad_system: inline::AdSystem {
        version: Some("1.0".to_string()),
        name: "My Ad System".to_string(),
    },
    ad_title: Some(inline::AdTitle {
        value: "Sample Advertisement".to_string()
    }),
    // ... additional fields
    creatives: Creatives { creative: vec![] },
};

let ad = Ad::new_inline("ad-123".to_string(), inline);
vast.add_ad(ad);

// Serialize to XML
let xml = vast_rs::to_string(&vast)?;
```

### Parsing VAST XML

```rust
use vast_rs::v4_3::Vast;

let xml = r#"<VAST version="4.3">...</VAST>"#;
let vast: Vast = vast_rs::from_str(xml)?;
```

## Supported Elements

- **Core Elements**: VAST, Ad, InLine, Wrapper
- **Creative Types**: Linear, NonLinearAds, CompanionAds
- **Media & Tracking**: MediaFiles, TrackingEvents, Impression
- **Advanced Features**: AdVerifications (OMID), Extensions, Pricing, Icons
- **Event Types**: All standard VAST tracking events (start, complete, mute, etc.)

## License

This project is licensed under MIT OR Apache-2.0.
