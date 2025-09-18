use vast_rs::to_string;
use vast_rs::v4_3::*;

fn main() {
    // Test empty VAST
    let vast = Vast::new();
    let xml = to_string(&vast).unwrap();
    println!("Empty VAST XML:\n{}\n", xml);

    // Test VAST with Ad
    let mut vast2 = Vast::new();
    let inline = InLine {
        ad_system: inline::AdSystem {
            version: Some("1.0".to_string()),
            name: "Test Ad System".to_string(),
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

    let ad = Ad::new_inline("ad-123".to_string(), inline);
    vast2.add_ad(ad);

    let xml2 = to_string(&vast2).unwrap();
    println!("VAST with Ad XML:\n{}", xml2);
}

