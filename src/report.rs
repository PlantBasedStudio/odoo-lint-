use crate::severity::Severity;
use colored::Colorize;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub rule_id: String,
    pub severity: Severity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
}

impl Diagnostic {
    pub fn error(rule_id: &str, message: impl Into<String>) -> Self {
        Self {
            rule_id: rule_id.to_string(),
            severity: Severity::Error,
            message: message.into(),
            file: None,
            line: None,
        }
    }

    pub fn warning(rule_id: &str, message: impl Into<String>) -> Self {
        Self {
            rule_id: rule_id.to_string(),
            severity: Severity::Warning,
            message: message.into(),
            file: None,
            line: None,
        }
    }

    pub fn info(rule_id: &str, message: impl Into<String>) -> Self {
        Self {
            rule_id: rule_id.to_string(),
            severity: Severity::Info,
            message: message.into(),
            file: None,
            line: None,
        }
    }

    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn with_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }

    pub fn format_text(&self) -> String {
        let icon = match self.severity {
            Severity::Error => "✖".red().bold().to_string(),
            Severity::Warning => "⚠".yellow().bold().to_string(),
            Severity::Info => "ℹ".blue().to_string(),
        };

        let rule = format!("[{}]", self.rule_id);
        let location = match (&self.file, &self.line) {
            (Some(f), Some(l)) => format!(" {}:{}", f, l),
            (Some(f), None) => format!(" {}", f),
            _ => String::new(),
        };

        format!("{} {}{}: {}", icon, rule, location, self.message)
    }
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
}

impl Report {
    pub fn print_text(&self) {
        for d in &self.diagnostics {
            println!("{}", d.format_text());
        }

        let errors = self.diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
        let warnings = self.diagnostics.iter().filter(|d| d.severity == Severity::Warning).count();
        let infos = self.diagnostics.iter().filter(|d| d.severity == Severity::Info).count();

        println!();
        if errors == 0 && warnings == 0 && infos == 0 {
            println!("{}", "✓ No issues found!".green().bold());
        } else {
            println!(
                "Found: {} error(s), {} warning(s), {} info(s)",
                errors.to_string().red(),
                warnings.to_string().yellow(),
                infos.to_string().blue(),
            );
        }
    }

    pub fn print_json(&self) {
        println!("{}", serde_json::to_string_pretty(&self.diagnostics).unwrap_or_default());
    }

    pub fn exit_code(&self) -> i32 {
        if self.diagnostics.iter().any(|d| d.severity == Severity::Error) {
            2
        } else if self.diagnostics.iter().any(|d| d.severity == Severity::Warning) {
            1
        } else {
            0
        }
    }
}
