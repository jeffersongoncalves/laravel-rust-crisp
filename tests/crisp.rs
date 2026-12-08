use laravel_rust_crisp::{CrispSettings, Visitor, script};

const ID: &str = "0f0e0d0c-1234-5678-9abc-def012345678";

fn settings(identify_users: bool) -> CrispSettings {
    CrispSettings {
        website_id: Some(ID.into()),
        identify_users,
        ..CrispSettings::default()
    }
}

#[test]
fn renders_the_loader_and_identifies_the_visitor() {
    let visitor = Visitor {
        name: Some("Ana </script>".into()),
        email: Some("ana@example.com".into()),
    };
    let html = script(&settings(true), Some(&visitor), Some("n"));
    assert!(html.starts_with(r#"<script nonce="n">"#));
    assert!(html.contains(&format!("window.CRISP_WEBSITE_ID = \"{ID}\";")));
    assert!(html.contains(r#"["set", "user:email", ["ana@example.com"]]"#));
    assert!(html.contains(r#"["set", "user:nickname", ["Ana "#));
    assert!(html.contains("u003C/script"));
    assert!(!html.contains("Ana </script>"));

    let anonymous = script(&settings(false), Some(&visitor), None);
    assert!(!anonymous.contains("user:email"));
}

#[test]
fn renders_nothing_without_a_valid_website_id() {
    assert_eq!(script(&CrispSettings::default(), None, None), "");
    let mut bad = settings(false);
    bad.website_id = Some("not-a-uuid".into());
    assert_eq!(script(&bad, None, None), "");
}
