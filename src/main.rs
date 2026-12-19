#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(any(windows, test))]
mod ui;
use std::path::PathBuf;
fn main() -> anyhow::Result<()> {
    let a: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let mut tick = |_: f32, _: &str| Ok(());
    if a.len() >= 2 {
        let r = match a[0].to_str().unwrap_or("") {
            "pack" if a.len() >= 3 => nati::pack(&a[2..], &a[1], 6, &mut tick)?,
            "test" => nati::unpack(&a[1], None, &mut tick)?,
            "extract" if a.len() == 3 => nati::unpack(&a[1], Some(&a[2]), &mut tick)?,
            _ => anyhow::bail!("pack OUT INPUT... | test ARCHIVE | extract ARCHIVE DIR"),
        };
        println!("{}", r.summary());
        return Ok(());
    }
    #[cfg(windows)]
    ui::start(a);
    Ok(())
}
