use std::path::Path;

use odoo_lint::config::Config;
use odoo_lint::lint_module;
use odoo_lint::severity::Severity;

#[test]
fn test_valid_module_no_errors() {
    let config = Config::default();
    let report = lint_module(Path::new("tests/fixtures/valid_module"), &config).unwrap();

    let errors: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();

    assert!(
        errors.is_empty(),
        "Valid module should have no errors, but got: {:?}",
        errors.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}

#[test]
fn test_missing_license_has_errors() {
    let config = Config::default();
    let report = lint_module(Path::new("tests/fixtures/missing_license"), &config).unwrap();

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "M01" && d.message.contains("license")),
        "Should report missing license field"
    );

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "M02"),
        "Should report bad version format"
    );
}

#[test]
fn test_bad_xml_detected() {
    let config = Config::default();
    let report = lint_module(Path::new("tests/fixtures/bad_xml"), &config).unwrap();

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "X01"),
        "Should detect malformed XML"
    );
}

#[test]
fn test_sql_injection_detected() {
    let config = Config::default();
    let report = lint_module(Path::new("tests/fixtures/sql_injection"), &config).unwrap();

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "P03"),
        "Should detect SQL injection pattern"
    );

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "P01"),
        "Should detect bad model name"
    );

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "P05"),
        "Should detect sudo without comment"
    );
}

#[test]
fn test_nonexistent_module() {
    let config = Config::default();
    let report = lint_module(Path::new("tests/fixtures/does_not_exist"), &config).unwrap();

    assert!(
        report.diagnostics.iter().any(|d| d.rule_id == "M00"),
        "Should report that path doesn't exist"
    );
}

#[test]
fn test_level_filtering() {
    let mut config = Config::default();
    config.max_level = 1;

    let report = lint_module(Path::new("tests/fixtures/sql_injection"), &config).unwrap();

    assert!(
        !report.diagnostics.iter().any(|d| d.rule_id.starts_with('P')),
        "Level 1 should not include Python rules"
    );
}

#[test]
fn test_severity_filtering() {
    let mut config = Config::default();
    config.min_severity = Severity::Error;

    let report = lint_module(Path::new("tests/fixtures/valid_module"), &config).unwrap();

    assert!(
        !report.diagnostics.iter().any(|d| d.severity == Severity::Info),
        "Should filter out info-level diagnostics"
    );
    assert!(
        !report.diagnostics.iter().any(|d| d.severity == Severity::Warning),
        "Should filter out warning-level diagnostics"
    );
}

#[test]
fn test_ignore_rules() {
    let mut config = Config::default();
    config.ignore_rules.insert("M05".to_string());
    config.ignore_rules.insert("S03".to_string());

    let report = lint_module(Path::new("tests/fixtures/missing_license"), &config).unwrap();

    assert!(
        !report.diagnostics.iter().any(|d| d.rule_id == "M05"),
        "M05 should be ignored"
    );
}

#[test]
fn test_json_output_doesnt_panic() {
    let config = Config::default();
    let report = lint_module(Path::new("tests/fixtures/valid_module"), &config).unwrap();
    let json = serde_json::to_string_pretty(&report.diagnostics).unwrap();
    assert!(json.starts_with('['));
}
