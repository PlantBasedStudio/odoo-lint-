use std::collections::HashSet;
use std::path::Path;

use walkdir::WalkDir;

use crate::config::Config;
use crate::parsers::manifest::Manifest;
use crate::report::Diagnostic;

pub fn check(module_path: &Path, manifest: &Manifest, _config: &Config) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    check_s01(module_path, &mut diags);
    check_s02(module_path, &mut diags);
    check_s03(module_path, &mut diags);
    check_s04(module_path, &mut diags);
    check_s05(module_path, manifest, &mut diags);

    diags
}

fn check_s01(module_path: &Path, diags: &mut Vec<Diagnostic>) {
    if !module_path.join("__init__.py").exists() {
        diags.push(Diagnostic::error(
            "S01",
            "structure: __init__.py manquant à la racine du module",
        ));
    }

    for entry in WalkDir::new(module_path)
        .min_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let dir_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(dir_name, "static" | "__pycache__" | ".git" | "node_modules") {
            continue;
        }

        let has_py_files = std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .any(|e| {
                e.path().extension().and_then(|ext| ext.to_str()) == Some("py")
                    && e.path().file_name().and_then(|n| n.to_str()) != Some("__init__.py")
            });

        if has_py_files && !path.join("__init__.py").exists() {
            let rel_path = path.strip_prefix(module_path).unwrap_or(path);
            diags.push(Diagnostic::error(
                "S01",
                format!("structure: __init__.py manquant dans {}/", rel_path.display()),
            ));
        }
    }
}

fn check_s02(module_path: &Path, diags: &mut Vec<Diagnostic>) {
    if !module_path.join("security/ir.model.access.csv").exists() {
        diags.push(Diagnostic::warning(
            "S02",
            "structure: security/ir.model.access.csv absent",
        ));
    }
}

fn check_s03(module_path: &Path, diags: &mut Vec<Diagnostic>) {
    if !module_path.join("static/description/icon.png").exists() {
        diags.push(Diagnostic::warning(
            "S03",
            "structure: static/description/icon.png absent",
        ));
    }
}

fn check_s04(module_path: &Path, diags: &mut Vec<Diagnostic>) {
    let has_readme = module_path.join("README.rst").exists()
        || module_path.join("README.md").exists()
        || module_path.join("readme.rst").exists()
        || module_path.join("readme.md").exists();

    if !has_readme {
        diags.push(Diagnostic::info(
            "S04",
            "structure: README.rst ou README.md absent",
        ));
    }
}

fn check_s05(module_path: &Path, manifest: &Manifest, diags: &mut Vec<Diagnostic>) {
    let mut referenced: HashSet<String> = HashSet::new();

    for key in &["data", "demo", "qweb"] {
        if let Some(val) = manifest.get(*key) {
            for f in val.as_string_list() {
                referenced.insert(normalize_path(&f));
            }
        }
    }

    for entry in WalkDir::new(module_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "xml" | "csv") {
            continue;
        }

        let rel_path = path.strip_prefix(module_path).unwrap_or(path);
        let rel_str = normalize_path(&rel_path.display().to_string());

        if rel_str.starts_with("static/") || rel_str.starts_with("static\\") {
            continue;
        }

        if !referenced.contains(&rel_str) {
            diags.push(Diagnostic::warning(
                "S05",
                format!("structure: fichier '{}' présent sur disque mais non référencé dans le manifest", rel_str),
            ));
        }
    }
}

fn normalize_path(p: &str) -> String {
    p.replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path("views\\my_view.xml"), "views/my_view.xml");
        assert_eq!(normalize_path("views/my_view.xml"), "views/my_view.xml");
    }
}
