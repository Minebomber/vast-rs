use vast_rs::v4_3::*;
use vast_rs::v4_3::pricing::{Pricing, PricingModel};
use vast_rs::v4_3::non_linear::{StaticResource, NonLinearClickThrough};
use vast_rs::{from_str, to_string};

#[test]
fn test_empty_vast_serialization() {
    let vast = Vast::new();
    let xml = to_string(&vast).unwrap();
    assert!(xml.contains("<VAST version=\"4.3\""));
    assert!(xml.contains("/>") || xml.contains("</VAST>"));
}

#[test]
fn test_vast_with_inline_ad() {
    let mut vast = Vast::new();

    // Create an inline ad
    let inline = InLine {
        ad_system: inline::AdSystem {
            version: Some("1.0".to_string()),
            name: "Test Ad System".to_string(),
        },
        ad_title: Some(inline::AdTitle { value: "Test Ad".to_string() }),
        advertiser: Some(inline::Advertiser {
            id: Some("advertiser-123".to_string()),
            name: "Test Advertiser".to_string(),
        }),
        impressions: vec![inline::Impression {
            id: Some("impression-1".to_string()),
            uri: Uri::new("https://example.com/impression".to_string()),
        }],
        categories: vec![],
        description: Some(inline::Description { value: "A test advertisement".to_string() }),
        survey: None,
        errors: vec![],
        viewable_impression: None,
        ad_verifications: None,
        extensions: None,
        pricing: Some(Pricing {
            model: PricingModel::CPM,
            currency: "USD".to_string(),
            value: 25.0,
        }),
        creatives: Creatives {
            creative: vec![Creative::new_linear(Linear {
                skip_offset: None,
                duration: Duration::new("00:00:30".to_string()),
                media_files: MediaFiles {
                    media_file: vec![MediaFile {
                        id: Some("media-1".to_string()),
                        delivery: DeliveryType::Progressive,
                        mime_type: MimeType::new("video/mp4".to_string()),
                        width: Some(1920),
                        height: Some(1080),
                        codec: Some("h264".to_string()),
                        bitrate: Some(2500),
                        min_bitrate: None,
                        max_bitrate: None,
                        scalable: Some(true),
                        maintain_aspect_ratio: Some(true),
                        api_framework: None,
                        file_size: None,
                        media_rating: None,
                        uri: Uri::new("https://example.com/video.mp4".to_string()),
                    }],
                    mezzanine: None,
                    interactive_creative_files: vec![],
                    closed_caption_files: None,
                },
                ad_parameters: None,
                video_clicks: Some(linear::VideoClicks {
                    click_through: Some(linear::ClickThrough {
                        id: Some("clickthrough-1".to_string()),
                        uri: Uri::new("https://example.com/click".to_string()),
                    }),
                    click_tracking: vec![],
                    custom_clicks: vec![],
                }),
                tracking_events: Some(TrackingEvents {
                    tracking: vec![
                        Tracking {
                            event: TrackingEvent::Start,
                            offset: None,
                            uri: Uri::new("https://example.com/start".to_string()),
                        },
                        Tracking {
                            event: TrackingEvent::Complete,
                            offset: None,
                            uri: Uri::new("https://example.com/complete".to_string()),
                        },
                    ],
                }),
                icons: None,
            })],
        },
    };

    let ad = Ad::new_inline("ad-123".to_string(), inline);
    vast.add_ad(ad);

    // Serialize to XML
    let xml = to_string(&vast).unwrap();

    // Basic assertions
    assert!(xml.contains("<VAST version=\"4.3\""));
    assert!(xml.contains("<Ad id=\"ad-123\""));
    assert!(xml.contains("<InLine>"));
    assert!(xml.contains("<AdSystem"));
    assert!(xml.contains("Test Ad System"));
    // Check for duration in the XML - it should be present
    // Note: The actual format might vary, so let's check the key components
    assert!(xml.contains("00:00:30"));
    assert!(xml.contains("<MediaFile"));
    assert!(xml.contains("video/mp4"));
}

#[test]
fn test_vast_deserialization() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<VAST version="4.3">
    <Ad id="ad-456">
        <InLine>
            <AdSystem version="1.0">Example System</AdSystem>
            <AdTitle><![CDATA[Sample Ad]]></AdTitle>
            <Impression id="imp-1">https://example.com/track/impression</Impression>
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

    let vast: Vast = from_str(xml).unwrap();

    assert_eq!(vast.version, "4.3");
    assert_eq!(vast.ads.len(), 1);

    let ad = &vast.ads[0];
    assert_eq!(ad.id, "ad-456");

    let inline = ad.inline.as_ref().expect("Expected InLine ad");
    assert_eq!(inline.ad_system.name, "Example System");
    assert_eq!(inline.ad_title.as_ref().map(|t| t.value.as_str()), Some("Sample Ad"));
    assert_eq!(inline.impressions.len(), 1);
    assert_eq!(inline.creatives.creative.len(), 1);
}

#[test]
fn test_wrapper_ad() {
    let mut vast = Vast::new();

    let wrapper = Wrapper {
        follow_additional_wrappers: Some(true),
        allow_multiple_ads: Some(false),
        fallback_on_no_ad: None,
        ad_system: wrapper::WrapperAdSystem {
            version: Some("2.0".to_string()),
            name: "Wrapper System".to_string(),
        },
        vast_ad_tag_uri: wrapper::VASTAdTagURI {
            uri: Uri::new("https://example.com/vast/wrapped.xml".to_string()),
        },
        impressions: vec![wrapper::WrapperImpression {
            id: Some("wrapper-imp-1".to_string()),
            uri: Uri::new("https://example.com/wrapper/impression".to_string()),
        }],
        errors: vec![wrapper::WrapperError { uri: Uri::new("https://example.com/wrapper/error".to_string()) }],
        viewable_impression: None,
        ad_verifications: None,
        extensions: None,
        pricing: None,
        creatives: None,
        blocked_ad_categories: vec![],
    };

    let ad = Ad::new_wrapper("wrapper-ad-1".to_string(), wrapper);
    vast.add_ad(ad);

    let xml = to_string(&vast).unwrap();

    assert!(xml.contains("<Wrapper"));
    assert!(xml.contains("<VASTAdTagURI>"));
    assert!(xml.contains("https://example.com/vast/wrapped.xml"));
}

#[test]
fn test_non_linear_creative() {
    let non_linear = NonLinearAds {
        tracking_events: None,
        non_linear: vec![NonLinear {
            id: Some("overlay-1".to_string()),
            width: 300,
            height: 250,
            expanded_width: None,
            expanded_height: None,
            scalable: Some(false),
            maintain_aspect_ratio: Some(true),
            min_suggested_duration: None,
            api_framework: None,
            static_resource: Some(StaticResource {
                creative_type: "image/png".to_string(),
                uri: Uri::new("https://example.com/overlay.png".to_string()),
            }),
            iframe_resource: None,
            html_resource: None,
            click_through: Some(NonLinearClickThrough {
                uri: Uri::new("https://example.com/click".to_string()),
            }),
            click_tracking: vec![],
            ad_parameters: None,
        }],
    };

    let creative = Creative::new_non_linear(non_linear);
    let creatives = Creatives {
        creative: vec![creative],
    };

    // Would be part of an InLine ad
    let inline = InLine {
        ad_system: inline::AdSystem {
            version: None,
            name: "Test".to_string(),
        },
        ad_title: None,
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
        creatives,
    };

    let ad = Ad::new_inline("non-linear-ad".to_string(), inline);
    let mut vast = Vast::new();
    vast.add_ad(ad);

    let xml = to_string(&vast).unwrap();

    assert!(xml.contains("<NonLinearAds>"));
    assert!(xml.contains("<NonLinear"));
    assert!(xml.contains("width=\"300\""));
    assert!(xml.contains("height=\"250\""));
    assert!(xml.contains("<StaticResource"));
    assert!(xml.contains("image/png"));
}