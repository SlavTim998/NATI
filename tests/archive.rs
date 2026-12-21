use nati::*;
use std::fs;
fn tick(_: f32, _: &str) -> anyhow::Result<()> {
    Ok(())
}
#[test]
fn roundtrip() -> anyhow::Result<()> {
    let t = tempfile::tempdir()?;
    let p = t.path().join("Данные");
    fs::create_dir_all(p.join("empty"))?;
    fs::write(p.join("a"), [])?;
    let data = "Привет, мир! 🌲".repeat(90000);
    fs::write(p.join("b.txt"), &data)?;
    for level in [1, 6, 9] {
        let arc = t.path().join(format!("{level}.nati"));
        let r = pack(&[p.clone()], &arc, level, &mut tick)?;
        assert!(r.packed < 10000);
        assert_eq!(unpack(&arc, None, &mut tick)?.files, 2);
        let check = unpack(&arc, None, &mut tick)?;
        assert_eq!(check.members, r.members);
        assert!(check
            .members
            .iter()
            .any(|e| e.path == "Данные/empty" && e.bytes.is_none()));
        assert!(check
            .members
            .iter()
            .any(|e| e.path == "Данные/a" && e.bytes == Some(0)));
        let out = unpack(&arc, Some(t.path()), &mut tick)?.path.join("Данные");
        assert_eq!(fs::read_to_string(out.join("b.txt"))?, data);
        assert!(out.join("empty").is_dir());
        assert_eq!(out.join("a").metadata()?.len(), 0);
        assert!(pack(&[p.clone()], &arc, level, &mut tick).is_err());
        let mut b = fs::read(&arc)?;
        b[17] ^= 1;
        fs::write(&arc, b)?;
        assert!(unpack(&arc, Some(t.path()), &mut tick).is_err());
    }
    Ok(())
}
#[test]
fn cancel() -> anyhow::Result<()> {
    let t = tempfile::tempdir()?;
    let p = t.path().join("a");
    fs::write(&p, b"test")?;
    let dest = t.path().join("b");
    assert!(pack(&[p], &dest, 1, &mut |_, _| anyhow::bail!("stop")).is_err());
    assert!(!dest.exists());
    Ok(())
}
#[test]
fn legacy() -> anyhow::Result<()> {
    use sha2::{Digest, Sha256};
    for name in ["file", "../escape", "C:/tmp", "con.txt", "a\\evil"] {
        let mut b = b"NATI\x02\r\n\x1a\x01\0\0\0".to_vec();
        b.extend((name.len() as u32).to_le_bytes());
        b.extend(name.as_bytes());
        b.extend(6u64.to_le_bytes());
        b.extend(0u64.to_le_bytes());
        b.extend([1, 6, 0, 0, 0, 0, 65, 128, 1, 0, 0]);
        b.extend(Sha256::digest(&b));
        let t = tempfile::tempdir()?;
        let arc = t.path().join("a.nati");
        fs::write(&arc, b)?;
        let r = unpack(&arc, Some(t.path()), &mut tick);
        if name == "file" {
            assert_eq!(fs::read(r?.path.join("file"))?, b"AAAAAA")
        } else {
            assert!(r.is_err())
        }
    }
    Ok(())
}

#[test]
fn nested_and_empty() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().join("a.zip");
    fs::create_dir_all(root.join("nested/folder"))?;
    let dest = dir.path().join("out.nati");
    pack(&[root], &dest, 6, &mut tick)?;
    let result = unpack(&dest, Some(dir.path()), &mut tick)?;
    assert!(result.path.join("a.zip/nested/folder").is_dir());
    Ok(())
}

#[test]
fn cancel_before_commit() -> anyhow::Result<()> {
    let t = tempfile::tempdir()?;
    let f = t.path().join("файл.txt");
    std::fs::write(&f, "пример")?;
    let dest = t.path().join("a.nati");
    let mut stop = |_: f32, stage: &str| {
        anyhow::ensure!(
            stage != "Сохранение архива" && stage != "Завершение проверки",
            "cancel"
        );
        Ok(())
    };
    assert!(pack(&[f.clone()], &dest, 1, &mut stop).is_err());
    assert!(!dest.exists());
    pack(&[f], &dest, 1, &mut tick)?;
    assert!(unpack(&dest, Some(t.path()), &mut stop).is_err());
    assert_eq!(std::fs::read_dir(t.path())?.count(), 2);
    Ok(())
}
#[test]
fn existing_folder_is_preserved() -> anyhow::Result<()> {
    let t = tempfile::tempdir()?;
    let f = t.path().join("a");
    std::fs::write(&f, b"new")?;
    let dest = t.path().join("test.nati");
    pack(&[f], &dest, 1, &mut tick)?;
    let old = t.path().join("test_NATI");
    std::fs::create_dir(&old)?;
    std::fs::write(old.join("a"), b"old")?;
    let r = unpack(&dest, Some(t.path()), &mut tick)?;
    assert_eq!(std::fs::read(old.join("a"))?, b"old");
    assert_eq!(std::fs::read(r.path.join("a"))?, b"new");
    Ok(())
}
