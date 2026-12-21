#![cfg_attr(all(windows, feature = "gui"), windows_subsystem = "windows")]
#[cfg(feature = "gui")]
mod ui;
use std::path::{Path, PathBuf};
const HELP: &str = "NATI • архиватор
  nati pack OUT.nati FILE_OR_DIR...
  nati list ARCHIVE.nati
  nati test ARCHIVE.nati
  nati extract ARCHIVE.nati [EXISTING_DIR]
Распаковка создаёт новую подпапку. По умолчанию используется текущий каталог.
Для консольной сборки замените nati на nati-cli.";
fn main() -> anyhow::Result<()> {
    let a: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let mut tick = |_: f32, _: &str| Ok(());
    let cmd = a.first().and_then(|v| v.to_str()).unwrap_or("");
    let r = match cmd {
        "--help" | "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        "--version" | "-V" => {
            println!("NATI {}", env!("NATI_VERSION"));
            return Ok(());
        }
        "pack" if a.len() >= 3 => nati::pack(&a[2..], &a[1], 6, &mut tick)?,
        "test" | "list" if a.len() == 2 => nati::unpack(&a[1], None, &mut tick)?,
        "extract" if (2..=3).contains(&a.len()) => nati::unpack(
            &a[1],
            Some(a.get(2).map(PathBuf::as_path).unwrap_or(Path::new("."))),
            &mut tick,
        )?,
        "pack" | "test" | "list" | "extract" => anyhow::bail!("{HELP}"),
        #[cfg(feature = "gui")]
        _ if a.is_empty() || a.iter().all(|p| p.exists()) => return ui::start(a),
        #[cfg(not(feature = "gui"))]
        _ if a.is_empty() => {
            println!("{HELP}");
            return Ok(());
        }
        _ => anyhow::bail!("{HELP}"),
    };
    if cmd == "list" {
        for m in &r.members {
            println!(
                "{:>12}  {}",
                m.bytes
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| "папка".into()),
                m.path
            );
        }
    }
    println!("{}", r.summary());
    if matches!(cmd, "pack" | "extract") {
        println!("{}", r.path.display())
    }
    Ok(())
}
