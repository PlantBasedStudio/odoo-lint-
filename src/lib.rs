pub mod config;
pub mod parsers;
pub mod report;
pub mod rules;
pub mod severity;

use std::path::Path;

use anyhow::Result;

use config::Config;
use report::{Diagnostic, Report};

pub fn lint_module(module_path: &Path, config: &Config) -> Result<Report> {
    let mut diagnostics: Vec<Diagnostic> = Vec::new();

    if !module_path.exists() {
        diagnostics.push(Diagnostic::error(
            "M00",
            format!("le chemin '{}' n'existe pas", module_path.display()),
        ));
        return Ok(Report { diagnostics });
    }

    let manifest_path = module_path.join("__manifest__.py");
    if !manifest_path.exists() {
        diagnostics.push(Diagnostic::error(
            "M00",
            "fichier __manifest__.py introuvable — est-ce bien un module Odoo ?",
        ));
        return Ok(Report { diagnostics });
    }

    if config.max_level >= 1 {
        match parsers::manifest::parse_manifest(&manifest_path) {
            Ok(manifest) => {
                diagnostics.extend(rules::manifest::check(&manifest, module_path, config));

                if config.max_level >= 2 {
                    diagnostics.extend(rules::structure::check(module_path, &manifest, config));
                }

                if config.max_level >= 3 {
                    diagnostics.extend(rules::xml::check(module_path, &manifest, config));
                }
            }
            Err(e) => {
                diagnostics.push(Diagnostic::error(
                    "M00",
                    format!("impossible de parser __manifest__.py: {}", e),
                ));
            }
        }
    }

    if config.max_level >= 4 {
        diagnostics.extend(rules::python::check(module_path, config));
    }

    diagnostics.retain(|d| d.severity >= config.min_severity);

    diagnostics.retain(|d| !config.ignore_rules.contains(&d.rule_id));

    diagnostics.sort_by(|a, b| b.severity.cmp(&a.severity));

    Ok(Report { diagnostics })
}
