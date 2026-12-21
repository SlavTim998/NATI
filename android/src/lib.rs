use anyhow::{ensure, Result};
use jni::{
    objects::{JClass, JString},
    sys::jstring,
    JNIEnv,
};
use std::path::Path;
fn process(root: &Path, mode: i32) -> Result<String> {
    let mut tick = |_: f32, _: &str| Ok(());
    let input = root.join("input.nati");
    let r = match mode {
        0 => {
            let paths = std::fs::read_dir(root.join("input"))?
                .map(|x| x.map(|f| f.path()))
                .collect::<std::io::Result<Vec<_>>>()?;
            nati::pack(&paths, &root.join("output.nati"), 1, &mut tick)?
        }
        1 => nati::unpack(&input, None, &mut tick)?,
        2 => {
            let info = nati::unpack(&input, None, &mut tick)?;
            ensure!(
                info.raw <= 1_073_741_824 && info.members.len() <= 10000,
                "Мобильный лимит распаковки — 1 ГиБ и 10 000 объектов"
            );
            nati::unpack(&input, Some(root), &mut tick)?
        }
        _ => anyhow::bail!("Неизвестная операция"),
    };
    let mut out = format!("{} файлов\n{}\n", r.files, r.summary());
    for m in r.members.iter().take(500) {
        out.push_str(&format!(
            "\n{}   {}\n",
            m.path,
            m.bytes.map(nati::size).unwrap_or_else(|| "папка".into())
        ))
    }
    if r.members.len() > 500 {
        out.push_str("\nПоказаны первые 500 объектов")
    }
    Ok(out)
}
#[no_mangle]
pub extern "system" fn Java_online_mnati_archive_Core_run(
    mut env: JNIEnv,
    _: JClass,
    path: JString,
    mode: i32,
) -> jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<String> {
        let p: String = env.get_string(&path)?.into();
        process(Path::new(&p), mode)
    }))
    .unwrap_or_else(|_| Err(anyhow::anyhow!("Ошибка обработки архива")));
    match result.and_then(|s| Ok(env.new_string(s)?.into_raw())) {
        Ok(p) => p,
        Err(e) => {
            let _ = env.throw_new("java/io/IOException", format!("{e:#}"));
            std::ptr::null_mut()
        }
    }
}
