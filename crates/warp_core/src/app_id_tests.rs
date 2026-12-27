use super::*;

#[test]
fn test_parse_valid_app_id() {
    let app_id_string = "com.example.App";
    let app_id = AppId::parse(app_id_string).expect("should not fail to parse");
    assert_eq!(app_id.qualifier(), "com");
    assert_eq!(app_id.organization(), "example");
    assert_eq!(app_id.application_name(), "App");
    assert_eq!(app_id_string, &app_id.to_string());
}

#[test]
fn github_bundle_id_keeps_the_account_and_application_name_separate() {
    let id = AppId::parse("io.github.yalin28.WarpWisp").unwrap();

    assert_eq!(id.qualifier(), "io.github");
    assert_eq!(id.organization(), "yalin28");
    assert_eq!(id.application_name(), "WarpWisp");
    assert_eq!(id.to_string(), "io.github.yalin28.WarpWisp");
}

#[test]
fn test_parse_invalid_app_id() {
    assert!(
        AppId::parse("com.example").is_err(),
        "should fail to parse two-part app ID string"
    );
    assert!(
        AppId::parse("com.example.App.Blah").is_err(),
        "should fail to parse four-part app ID string"
    );
}
