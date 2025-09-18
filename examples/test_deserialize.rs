use vast_rs::v4_3::*;
use vast_rs::{from_str, to_string};

fn main() {
    let xml1 = r#"<VAST version="4.3"/>"#;
    match from_str::<Vast>(xml1) {
        Ok(vast) => println!("Parsed empty VAST successfully: version={}", vast.version),
        Err(e) => println!("Failed to parse empty VAST: {:?}", e),
    }

    let xml2 = r#"<?xml version="1.0" encoding="UTF-8"?>
<VAST version="4.3">
    <Ad id="ad-456">
        <InLine>
            <AdSystem version="1.0">Example System</AdSystem>
            <AdTitle>Sample Ad</AdTitle>
            <Creatives>
                <Creative>
                    <Linear>
                        <Duration>00:00:15</Duration>
                        <MediaFiles>
                            <MediaFile delivery="progressive" type="video/mp4" width="640" height="360">
                                https://example.com/media/video.mp4
                            </MediaFile>
                        </MediaFiles>
                    </Linear>
                </Creative>
            </Creatives>
        </InLine>
    </Ad>
</VAST>"#;

    match from_str::<Vast>(xml2) {
        Ok(vast) => {
            println!("Parsed VAST with Ad successfully:");
            println!("  Version: {}", vast.version);
            println!("  Number of ads: {}", vast.ads.len());
            if !vast.ads.is_empty() {
                println!("  First ad ID: {}", vast.ads[0].id);
            }
        }
        Err(e) => println!("Failed to parse VAST with Ad: {:?}", e),
    }

    // Now test round-trip
    println!("\nRound-trip test:");
    let mut vast = Vast::new();
    let inline = InLine {
        ad_system: inline::AdSystem {
            version: Some("1.0".to_string()),
            name: "Test System".to_string(),
        },
        ad_title: Some(inline::AdTitle {
            value: "Test Ad".to_string(),
        }),
        advertiser: None,
        impressions: vec![],
        categories: vec![],
        description: None,
        survey: None,
        errors: vec![],
        viewable_impression: None,
        ad_verifications: None,
        extensions: None,
        pricing: None,
        creatives: Creatives { creative: vec![] },
    };
    vast.add_ad(Ad::new_inline("test-ad".to_string(), inline));

    let xml = to_string(&vast).unwrap();
    println!("Generated XML:\n{}", xml);

    match from_str::<Vast>(&xml) {
        Ok(_) => println!("Successfully parsed generated XML"),
        Err(e) => println!("Failed to parse generated XML: {:?}", e),
    }
}

