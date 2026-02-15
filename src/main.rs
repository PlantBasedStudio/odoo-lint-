use std::collections::HashSet;
use std::path::PathBuf;
use std::process;

use clap::Parser;

use odoo_lint::config::{self, Config, OutputFormat};
use odoo_lint::severity::Severity;

#[derive(Parser)]
#[command(name = "odoo-lint")]
#[command(version)]
#[command(about = "Validateur statique de modules Odoo", long_about = None)]
struct Cli {
    path: PathBuf,

    #[arg(long, default_value = "4")]
    level: u8,

    #[arg(long, default_value = "text")]
    format: String,

    #[arg(long, default_value = "info")]
    severity: String,

    #[arg(long)]
    odoo_version: Option<String>,

    #[arg(long)]
    ignore: Option<String>,

    #[arg(long)]
    config: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();

    let mut cfg = if let Some(ref config_path) = cli.config {
        match config::load_toml_config(config_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Erreur de configuration: {}", e);
                process::exit(2);
            }
        }
    } else {
        let module_config = cli.path.join(".odoolint.toml");
        let local_config = PathBuf::from(".odoolint.toml");

        if module_config.exists() {
            config::load_toml_config(&module_config).unwrap_or_default()
        } else if local_config.exists() {
            config::load_toml_config(&local_config).unwrap_or_default()
        } else {
            Config::default()
        }
    };

    cfg.max_level = cli.level.clamp(1, 4);

    cfg.format = match cli.format.as_str() {
        "json" => OutputFormat::Json,
        _ => OutputFormat::Text,
    };

    if let Some(sev) = Severity::from_str_loose(&cli.severity) {
        cfg.min_severity = sev;
    }

    if cli.odoo_version.is_some() {
        cfg.odoo_version = cli.odoo_version;
    }

    if let Some(ref ignore) = cli.ignore {
        let extra: HashSet<String> = ignore.split(',').map(|s| s.trim().to_string()).collect();
        cfg.ignore_rules.extend(extra);
    }

    match odoo_lint::lint_module(&cli.path, &cfg) {
        Ok(report) => {
            match cfg.format {
                OutputFormat::Text => report.print_text(),
                OutputFormat::Json => report.print_json(),
            }
            process::exit(report.exit_code());
        }
        Err(e) => {
            eprintln!("Erreur fatale: {}", e);
            process::exit(2);
        }
    }
}
