use std::path::Path;

use regex::Regex;
use walkdir::WalkDir;

use crate::config::Config;
use crate::report::Diagnostic;

pub fn check(module_path: &Path, _config: &Config) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    for entry in WalkDir::new(module_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("py") {
            continue;
        }

        let rel_path = path
            .strip_prefix(module_path)
            .unwrap_or(path)
            .display()
            .to_string()
            .replace('\\', "/");

        let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if filename == "__manifest__.py" {
            continue;
        }

        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };

        check_p01(&content, &rel_path, &mut diags);
        check_p02(&content, &rel_path, &mut diags);
        check_p03(&content, &rel_path, &mut diags);
        check_p04(&content, &rel_path, &mut diags);
        check_p05(&content, &rel_path, &mut diags);
    }

    diags
}

fn check_p01(content: &str, file_path: &str, diags: &mut Vec<Diagnostic>) {
    let re = Regex::new(r#"_name\s*=\s*['\"]([^'\"]+)['\"]"#).unwrap();
    let valid_name = Regex::new(r"^[a-z][a-z0-9]*(\.[a-z][a-z0-9]*)*$").unwrap();

    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if !trimmed.starts_with("_name") {
            continue;
        }

        if let Some(caps) = re.captures(trimmed) {
            let name = &caps[1];
            if !valid_name.is_match(name) {
                diags.push(
                    Diagnostic::warning(
                        "P01",
                        format!(
                            "python: nom de modèle '{}' invalide (attendu: minuscules avec points, ex: my.model)",
                            name
                        ),
                    )
                    .with_file(file_path)
                    .with_line(line_num + 1),
                );
            }
        }
    }
}

fn check_p02(content: &str, file_path: &str, diags: &mut Vec<Diagnostic>) {
    let class_re = Regex::new(r"^class\s+\w+\s*\(").unwrap();
    let name_re = Regex::new(r#"^\s+_name\s*=\s*['\"]([^'\"]+)['\"]"#).unwrap();
    let desc_re = Regex::new(r#"^\s+_description\s*="#).unwrap();

    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        if !class_re.is_match(lines[i]) {
            i += 1;
            continue;
        }

        let class_start = i;
        i += 1;

        let mut has_name = false;
        let mut model_name = String::new();
        let mut has_description = false;
        let name_line;

        let mut found_name_line = class_start;
        while i < lines.len() && !class_re.is_match(lines[i]) {
            if let Some(caps) = name_re.captures(lines[i]) {
                has_name = true;
                model_name = caps[1].to_string();
                found_name_line = i;
            }
            if desc_re.is_match(lines[i]) {
                has_description = true;
            }
            i += 1;
        }
        name_line = found_name_line;

        if has_name && !has_description {
            diags.push(
                Diagnostic::info(
                    "P02",
                    format!("python: modèle '{}' n'a pas de _description", model_name),
                )
                .with_file(file_path)
                .with_line(name_line + 1),
            );
        }
    }
}

fn check_p03(content: &str, file_path: &str, diags: &mut Vec<Diagnostic>) {
    let patterns = [
        Regex::new(r#"\.(cr|env\.cr|_cr)\.(execute|mogrify)\(\s*f['\"]"#).unwrap(),
        Regex::new(r#"\.(cr|env\.cr|_cr)\.(execute|mogrify)\(\s*['\"].*\.format\("#).unwrap(),
        Regex::new(r#"\.(cr|env\.cr|_cr)\.(execute|mogrify)\(\s*['\"].*%\s"#).unwrap(),
    ];

    for (line_num, line) in content.lines().enumerate() {
        for pattern in &patterns {
            if pattern.is_match(line) {
                diags.push(
                    Diagnostic::error(
                        "P03",
                        "python: SQL brut avec interpolation de chaîne détecté (risque d'injection SQL)",
                    )
                    .with_file(file_path)
                    .with_line(line_num + 1),
                );
                break;
            }
        }
    }
}

fn check_p04(content: &str, file_path: &str, diags: &mut Vec<Diagnostic>) {
    let bad_import = Regex::new(r"^(from\s+openerp\b|import\s+openerp\b)").unwrap();

    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if bad_import.is_match(trimmed) {
            diags.push(
                Diagnostic::info(
                    "P04",
                    "python: import de style ancien détecté (openerp → odoo)",
                )
                .with_file(file_path)
                .with_line(line_num + 1),
            );
        }
    }
}

fn check_p05(content: &str, file_path: &str, diags: &mut Vec<Diagnostic>) {
    let sudo_re = Regex::new(r"\.sudo\(\)").unwrap();

    let lines: Vec<&str> = content.lines().collect();
    for (line_num, line) in lines.iter().enumerate() {
        if !sudo_re.is_match(line) {
            continue;
        }

        if line.contains('#') {
            continue;
        }
        
        if line_num > 0 && lines[line_num - 1].trim().starts_with('#') {
            continue;
        }

        diags.push(
            Diagnostic::warning(
                "P05",
                "python: appel à .sudo() sans commentaire justificatif",
            )
            .with_file(file_path)
            .with_line(line_num + 1),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p01_valid_name() {
        let content = "    _name = 'my.model'\n";
        let mut diags = Vec::new();
        check_p01(content, "test.py", &mut diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn test_p01_bad_name() {
        let content = "    _name = 'My.BadModel'\n";
        let mut diags = Vec::new();
        check_p01(content, "test.py", &mut diags);
        assert_eq!(diags.len(), 1);
    }

    #[test]
    fn test_p03_fstring_sql() {
        let content = r#"        self.env.cr.execute(f"SELECT * FROM {table}")"#;
        let mut diags = Vec::new();
        check_p03(content, "test.py", &mut diags);
        assert_eq!(diags.len(), 1);
    }

    #[test]
    fn test_p03_safe_sql() {
        let content = r#"        self.env.cr.execute("SELECT * FROM table WHERE id = %s", (id,))"#;
        let mut diags = Vec::new();
        check_p03(content, "test.py", &mut diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn test_p05_sudo_with_comment() {
        let content = "        self.sudo().write({})  # SUDO: needed for cross-company access\n";
        let mut diags = Vec::new();
        check_p05(content, "test.py", &mut diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn test_p05_sudo_without_comment() {
        let content = "        self.sudo().write({})\n";
        let mut diags = Vec::new();
        check_p05(content, "test.py", &mut diags);
        assert_eq!(diags.len(), 1);
    }
}
