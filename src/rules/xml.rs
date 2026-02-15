use std::collections::{HashMap, HashSet};
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use walkdir::WalkDir;

use crate::config::Config;
use crate::parsers::manifest::Manifest;
use crate::report::Diagnostic;

pub fn check(module_path: &Path, manifest: &Manifest, _config: &Config) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    let mut xml_files: Vec<String> = Vec::new();
    for key in &["data", "demo"] {
        if let Some(val) = manifest.get(*key) {
            for f in val.as_string_list() {
                if f.ends_with(".xml") {
                    xml_files.push(f);
                }
            }
        }
    }

    let mut all_xml_on_disk: Vec<std::path::PathBuf> = Vec::new();
    for entry in WalkDir::new(module_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("xml") {
            let rel = path.strip_prefix(module_path).unwrap_or(path);
            if !rel.starts_with("static") {
                all_xml_on_disk.push(path.to_path_buf());
            }
        }
    }


    let mut all_ids: HashMap<String, String> = HashMap::new();

    for xml_path in &all_xml_on_disk {
        let rel_path = xml_path
            .strip_prefix(module_path)
            .unwrap_or(xml_path)
            .display()
            .to_string();

        match std::fs::read_to_string(xml_path) {
            Ok(content) => {
                match check_x01_and_collect_ids(&content) {
                    Ok(ids) => {
                        for id in ids {
                            if let Some(prev_file) = all_ids.get(&id) {
                                diags.push(Diagnostic::error(
                                    "X02",
                                    format!(
                                        "xml: identifiant '{}' dupliqué (déjà défini dans {})",
                                        id, prev_file
                                    ),
                                ).with_file(&rel_path));
                            } else {
                                all_ids.insert(id, rel_path.clone());
                            }
                        }
                    }
                    Err(e) => {
                        diags.push(
                            Diagnostic::error("X01", format!("xml: fichier mal formé — {}", e))
                                .with_file(&rel_path),
                        );
                    }
                }
            }
            Err(e) => {
                diags.push(
                    Diagnostic::error("X01", format!("xml: impossible de lire le fichier — {}", e))
                        .with_file(&rel_path),
                );
            }
        }
    }

    check_x03(module_path, &mut diags);

    for xml_path in &all_xml_on_disk {
        let rel_path = xml_path
            .strip_prefix(module_path)
            .unwrap_or(xml_path)
            .display()
            .to_string();

        if let Ok(content) = std::fs::read_to_string(xml_path) {
            check_x04(&content, &rel_path, &mut diags);
        }
    }

    diags
}

fn check_x01_and_collect_ids(content: &str) -> Result<Vec<String>, String> {
    let mut reader = Reader::from_str(content);
    let mut ids = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let tag_name = String::from_utf8_lossy(e.name().as_ref()).to_string();

                if matches!(
                    tag_name.as_str(),
                    "record" | "template" | "menuitem" | "act_window" | "report"
                ) {
                    for attr in e.attributes() {
                        match attr {
                            Ok(a) => {
                                if a.key.as_ref() == b"id" {
                                    let id = String::from_utf8_lossy(&a.value).to_string();
                                    ids.push(id);
                                }
                            }
                            Err(e) => return Err(format!("attribute error: {}", e)),
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("parse error at position {}: {}", reader.error_position(), e)),
            _ => {}
        }
    }

    Ok(ids)
}

fn check_x03(module_path: &Path, diags: &mut Vec<Diagnostic>) {
    let csv_path = module_path.join("security/ir.model.access.csv");
    if !csv_path.exists() {
        return;
    }

    let Ok(content) = std::fs::read_to_string(&csv_path) else {
        return;
    };

    let mut declared_models: HashSet<String> = HashSet::new();
    for entry in WalkDir::new(module_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("py") {
            if let Ok(py_content) = std::fs::read_to_string(path) {
                for line in py_content.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("_name") {
                        if let Some(name) = extract_python_string(trimmed) {
                            declared_models.insert(name);
                        }
                    }
                }
            }
        }
    }

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(content.as_bytes());

    for result in rdr.records() {
        let Ok(record) = result else { continue };
        if let Some(model_ref) = record.get(2) {
            let model_name = model_ref
                .strip_prefix("model_")
                .unwrap_or(model_ref)
                .replace('_', ".");

            if !model_name.is_empty()
                && !declared_models.contains(&model_name)
                && !model_name.contains("/")
            {
                diags.push(
                    Diagnostic::warning(
                        "X03",
                        format!(
                            "acl: modèle '{}' référencé dans ir.model.access.csv mais non déclaré dans le module (peut provenir d'une dépendance)",
                            model_name
                        ),
                    )
                    .with_file("security/ir.model.access.csv"),
                );
            }
        }
    }
}

fn check_x04(content: &str, file_path: &str, diags: &mut Vec<Diagnostic>) {
    let mut reader = Reader::from_str(content);
    let is_demo = file_path.contains("demo");

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let tag_name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag_name == "data" {
                    let mut has_noupdate = false;
                    let mut noupdate_value = String::new();

                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"noupdate" {
                            has_noupdate = true;
                            noupdate_value = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }

                    if is_demo && (!has_noupdate || noupdate_value != "1") {
                        diags.push(
                            Diagnostic::info(
                                "X04",
                                "xml: les données de démo devraient avoir noupdate=\"1\"",
                            )
                            .with_file(file_path),
                        );
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
}

fn extract_python_string(line: &str) -> Option<String> {
    let after_eq = line.split('=').nth(1)?.trim();
    let s = after_eq.trim_matches(|c: char| c == '\'' || c == '"' || c.is_whitespace());
    if s.is_empty() {
        None
    } else {
        Some(s.to_string())
    }
}
