use std::collections::HashSet;
use std::path::Path;

use regex::Regex;

use crate::config::Config;
use crate::parsers::manifest::Manifest;
use crate::report::Diagnostic;

const REQUIRED_FIELDS: &[&str] = &["name", "version", "license", "depends"];

const RECOMMENDED_FIELDS: &[&str] = &["author", "website", "category"];

const VALID_LICENSES: &[&str] = &[
    "LGPL-3",
    "AGPL-3",
    "GPL-2",
    "GPL-3",
    "GPL-2 or any later version",
    "GPL-3 or any later version",
    "OEEL-1",
    "OPL-1",
    "Other proprietary",
    "Other OSI approved licence",
];

const STANDARD_CATEGORIES: &[&str] = &[
    "Accounting",
    "Discuss",
    "Document Management",
    "eCommerce",
    "Human Resources",
    "Inventory",
    "Manufacturing",
    "Marketing",
    "Point of Sale",
    "Productivity",
    "Project",
    "Purchases",
    "Sales",
    "Website",
    "Tools",
    "Technical",
    "Hidden",
    "Extra Tools",
    "Customizations",
    "Industries",
    "Services",
    "Localization",
    "Administration",
];

const FILE_KEYS: &[&str] = &["data", "demo", "qweb"];

pub fn check(manifest: &Manifest, module_path: &Path, config: &Config) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    check_m01(manifest, &mut diags);
    check_m02(manifest, config, &mut diags);
    check_m03(manifest, &mut diags);
    check_m04(manifest, &mut diags);
    check_m05(manifest, &mut diags);
    check_m06(manifest, module_path, &mut diags);
    check_m07(manifest, &mut diags);

    diags
}

fn check_m01(manifest: &Manifest, diags: &mut Vec<Diagnostic>) {
    for field in REQUIRED_FIELDS {
        if !manifest.contains_key(*field) {
            diags.push(Diagnostic::error(
                "M01",
                format!("manifest: champ obligatoire '{}' manquant", field),
            ));
        }
    }
}

fn check_m02(manifest: &Manifest, config: &Config, diags: &mut Vec<Diagnostic>) {
    let Some(version_val) = manifest.get("version") else {
        return;
    };
    let Some(version) = version_val.as_str() else {
        diags.push(Diagnostic::error("M02", "manifest: 'version' doit être une chaîne"));
        return;
    };

    let re = Regex::new(r"^\d+\.\d+\.\d+\.\d+\.\d+$").unwrap();
    if !re.is_match(version) {
        diags.push(Diagnostic::error(
            "M02",
            format!("manifest: version \"{}\" invalide (attendu: X.0.Y.Z.W, ex: 18.0.1.0.0)", version),
        ));
        return;
    }

    if let Some(ref expected) = config.odoo_version {
        let prefix = format!("{}.", expected);
        if !version.starts_with(&prefix) {
            diags.push(Diagnostic::error(
                "M02",
                format!(
                    "manifest: version \"{}\" ne correspond pas à la version Odoo cible {}",
                    version, expected
                ),
            ));
        }
    }
}

fn check_m03(manifest: &Manifest, diags: &mut Vec<Diagnostic>) {
    let Some(license_val) = manifest.get("license") else {
        return;
    };
    let Some(license) = license_val.as_str() else {
        diags.push(Diagnostic::error("M03", "manifest: 'license' doit être une chaîne"));
        return;
    };

    if !VALID_LICENSES.contains(&license) {
        diags.push(Diagnostic::error(
            "M03",
            format!(
                "manifest: licence \"{}\" non reconnue (valides: {})",
                license,
                VALID_LICENSES.join(", ")
            ),
        ));
    }
}

fn check_m04(manifest: &Manifest, diags: &mut Vec<Diagnostic>) {
    if let Some(val) = manifest.get("installable") {
        if val.as_bool() == Some(false) {
            diags.push(Diagnostic::warning(
                "M04",
                "manifest: 'installable' est False — le module ne sera pas installable",
            ));
        }
    }
    //! it's ok if absent
}

fn check_m05(manifest: &Manifest, diags: &mut Vec<Diagnostic>) {
    for field in RECOMMENDED_FIELDS {
        if !manifest.contains_key(*field) {
            diags.push(Diagnostic::warning(
                "M05",
                format!("manifest: champ recommandé '{}' absent", field),
            ));
        }
    }
}

fn check_m06(manifest: &Manifest, module_path: &Path, diags: &mut Vec<Diagnostic>) {
    let mut all_ok = true;

    for key in FILE_KEYS {
        if let Some(val) = manifest.get(*key) {
            let files = val.as_string_list();
            for file in &files {
                let full_path = module_path.join(file);
                if !full_path.exists() {
                    all_ok = false;
                    diags.push(Diagnostic::error(
                        "M06",
                        format!("manifest: fichier référencé '{}' (dans '{}') introuvable", file, key),
                    ));
                }
            }
        }
    }

    if all_ok {
        diags.push(Diagnostic::info(
            "M06",
            "manifest: tous les fichiers référencés existent".to_string(),
        ));
    }
}

fn check_m07(manifest: &Manifest, diags: &mut Vec<Diagnostic>) {
    let Some(cat_val) = manifest.get("category") else {
        return;
    };
    let Some(category) = cat_val.as_str() else {
        return;
    };

    let top_level = category.split('/').next().unwrap_or(category).trim();

    let known: HashSet<&str> = STANDARD_CATEGORIES.iter().copied().collect();
    if !known.contains(top_level) {
        diags.push(Diagnostic::info(
            "M07",
            format!(
                "manifest: catégorie \"{}\" non standard (catégories connues: {})",
                category,
                STANDARD_CATEGORIES.join(", ")
            ),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::manifest::ManifestValue;
    use std::collections::HashMap;

    fn make_valid_manifest() -> Manifest {
        let mut m = HashMap::new();
        m.insert("name".into(), ManifestValue::String("Test".into()));
        m.insert("version".into(), ManifestValue::String("18.0.1.0.0".into()));
        m.insert("license".into(), ManifestValue::String("LGPL-3".into()));
        m.insert("depends".into(), ManifestValue::List(vec![ManifestValue::String("base".into())]));
        m.insert("installable".into(), ManifestValue::Bool(true));
        m.insert("author".into(), ManifestValue::String("Test".into()));
        m.insert("website".into(), ManifestValue::String("https://test.com".into()));
        m.insert("category".into(), ManifestValue::String("Tools".into()));
        m.insert("data".into(), ManifestValue::List(vec![]));
        m
    }

    #[test]
    fn test_m01_all_present() {
        let m = make_valid_manifest();
        let mut diags = Vec::new();
        check_m01(&m, &mut diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn test_m01_missing_license() {
        let mut m = make_valid_manifest();
        m.remove("license");
        let mut diags = Vec::new();
        check_m01(&m, &mut diags);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("license"));
    }

    #[test]
    fn test_m02_valid_version() {
        let m = make_valid_manifest();
        let config = Config::default();
        let mut diags = Vec::new();
        check_m02(&m, &config, &mut diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn test_m02_bad_version() {
        let mut m = make_valid_manifest();
        m.insert("version".into(), ManifestValue::String("1.0".into()));
        let config = Config::default();
        let mut diags = Vec::new();
        check_m02(&m, &config, &mut diags);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("invalide"));
    }

    #[test]
    fn test_m03_valid_license() {
        let m = make_valid_manifest();
        let mut diags = Vec::new();
        check_m03(&m, &mut diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn test_m03_bad_license() {
        let mut m = make_valid_manifest();
        m.insert("license".into(), ManifestValue::String("MIT".into()));
        let mut diags = Vec::new();
        check_m03(&m, &mut diags);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("MIT"));
    }

    #[test]
    fn test_m04_installable_false() {
        let mut m = make_valid_manifest();
        m.insert("installable".into(), ManifestValue::Bool(false));
        let mut diags = Vec::new();
        check_m04(&m, &mut diags);
        assert_eq!(diags.len(), 1);
    }

    #[test]
    fn test_m05_missing_recommended() {
        let mut m = make_valid_manifest();
        m.remove("author");
        m.remove("website");
        let mut diags = Vec::new();
        check_m05(&m, &mut diags);
        assert_eq!(diags.len(), 2);
    }
}
