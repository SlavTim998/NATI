use anyhow::{bail, ensure, Context, Result};
use lzma_rust2::{Lzma2Options, Lzma2Reader, Lzma2Writer};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Seek, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
const MAGIC: &[u8; 8] = b"NATI\x03\r\n\x1a";
const OLD: &[u8; 8] = b"NATI\x02\r\n\x1a";
const MAX: u64 = 1 << 40;
const DIR: u64 = u64::MAX;
const CHUNK: usize = 1 << 20;
pub type Tick<'a> = dyn FnMut(f32, &str) -> Result<()> + 'a;
#[derive(Debug, PartialEq, Eq)]
pub struct Member {
    pub path: String,
    pub bytes: Option<u64>,
}
#[derive(Default, Debug)]
pub struct Report {
    pub raw: u64,
    pub packed: u64,
    pub files: u32,
    pub path: PathBuf,
    pub members: Vec<Member>,
}
pub fn size(n: u64) -> String {
    let mut v = n as f64;
    for unit in ["Б", "КиБ", "МиБ", "ГиБ", "ТиБ"] {
        if v < 1024.0 {
            return if unit == "Б" {
                format!("{n} Б")
            } else {
                format!("{v:.2} {unit}")
            };
        }
        v /= 1024.;
    }
    n.to_string()
}
impl Report {
    pub fn summary(&self) -> String {
        let diff = self.raw.abs_diff(self.packed);
        let pct = 100. * diff as f64 / self.raw.max(1) as f64;
        let text = if self.raw == 0 {
            "Нет данных".into()
        } else {
            format!(
                "{} {} ({pct:.2}%)",
                if self.raw >= self.packed {
                    "Экономия"
                } else {
                    "Увеличение"
                },
                size(diff)
            )
        };
        format!(
            "Исходно {}    •    Архив {}    •    {text}",
            size(self.raw),
            size(self.packed)
        )
    }
}
fn safe(s: &str) -> Result<()> {
    ensure!(
        !s.is_empty() && s.len() <= 32768 && s.split('/').count() <= 256,
        "Недопустимый путь"
    );
    for x in s.split('/') {
        let stem = x.split('.').next().unwrap().trim_end().to_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|p| {
            stem.strip_prefix(p)
                .is_some_and(|s| s.chars().count() == 1 && "0123456789¹²³".contains(s))
        });
        ensure!(
            !x.is_empty()
                && x.encode_utf16().count() <= 255
                && !device
                && !x.ends_with(['.', ' '])
                && !x
                    .chars()
                    .any(|c| c.is_control() || "\\:*?\"<>|".contains(c)),
            "Недопустимое имя файла"
        );
    }
    Ok(())
}
struct Entry {
    p: PathBuf,
    name: String,
    len: u64,
    time: SystemTime,
}
fn scan(p: &Path, name: String, out: &mut Vec<Entry>, tick: &mut Tick) -> Result<()> {
    safe(&name)?;
    if out.len() % 100 == 0 {
        tick(0., "Подсчёт файлов")?
    }
    ensure!(out.len() < 500000, "Слишком много объектов");
    let m = p
        .symlink_metadata()
        .with_context(|| p.display().to_string())?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(m.file_attributes() & 1024 == 0, "Ссылка: {}", p.display());
    }
    ensure!(
        m.is_dir() || m.is_file(),
        "Ссылки и специальные файлы не поддерживаются"
    );
    out.push(Entry {
        p: p.into(),
        name: name.clone(),
        len: if m.is_dir() { DIR } else { m.len() },
        time: m.modified()?,
    });
    if m.is_dir() {
        for child in fs::read_dir(p)? {
            let child = child?;
            let tail = child
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Имя не в UTF-8"))?;
            scan(&child.path(), format!("{name}/{tail}"), out, tick)?
        }
    }
    Ok(())
}
fn digest(f: &mut File, n: u64, tick: &mut Tick, start: f32, span: f32) -> Result<[u8; 32]> {
    f.rewind()?;
    let mut h = Sha256::new();
    let mut b = vec![0; CHUNK];
    let mut left = n;
    while left > 0 {
        tick(
            start + span * (1. - left as f32 / n as f32),
            "Проверка SHA-256",
        )?;
        let k = left.min(CHUNK as u64) as usize;
        f.read_exact(&mut b[..k])?;
        h.update(&b[..k]);
        left -= k as u64
    }
    Ok(h.finalize().into())
}
pub fn pack(paths: &[PathBuf], target: &Path, preset: u32, tick: &mut Tick) -> Result<Report> {
    ensure!(
        !paths.is_empty() && [1, 6, 9].contains(&preset),
        "Выберите файлы"
    );
    ensure!(!target.try_exists()?, "Архив с таким именем уже существует");
    let mut items = vec![];
    let mut seen = HashSet::new();
    for p in paths {
        let name = p
            .file_name()
            .and_then(|v| v.to_str())
            .context("Выберите папку внутри диска")?;
        ensure!(seen.insert(name.to_lowercase()), "Повтор имени: {name}");
        scan(p, name.into(), &mut items, tick)?;
    }
    let mut rep = Report {
        path: target.into(),
        ..Default::default()
    };
    ensure!(
        items.iter().map(|e| e.name.len()).sum::<usize>() <= 64 * CHUNK,
        "Превышен лимит имён"
    );
    seen.clear();
    for e in &items {
        ensure!(
            seen.insert(e.name.to_lowercase()),
            "Повтор пути без учёта регистра: {}",
            e.name
        );
        if e.len != DIR {
            ensure!(e.len <= MAX - rep.raw, "Лимит 1 ТиБ");
            rep.raw += e.len;
            rep.files += 1
        }
    }
    drop(seen);
    items.sort_by_cached_key(|e| {
        (
            e.len != DIR,
            if e.len == DIR {
                e.name.matches('/').count()
            } else {
                0
            },
            e.p.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase(),
            e.name.clone(),
        )
    });
    let mut tmp = tempfile::NamedTempFile::new_in(target.parent().unwrap_or(Path::new(".")))?;
    let f = tmp.as_file_mut();
    f.write_all(MAGIC)?;
    let mut opt = Lzma2Options::with_preset(preset);
    let dict = opt.lzma_options.dict_size.min(
        (rep.raw.min(1 << 26) as u32)
            .max(1 << 20)
            .next_power_of_two(),
    );
    opt.lzma_options.dict_size = dict;
    f.write_all(&dict.to_le_bytes())?;
    let mut z = Lzma2Writer::new(BufWriter::new(&mut *f), opt);
    z.write_all(&(items.len() as u32).to_le_bytes())?;
    let mut b = vec![0; CHUNK];
    let mut done = 0;
    for e in items {
        z.write_all(&(e.name.len() as u32).to_le_bytes())?;
        z.write_all(e.name.as_bytes())?;
        z.write_all(&e.len.to_le_bytes())?;
        let ns = e
            .time
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .min(u64::MAX as u128) as u64;
        z.write_all(&ns.to_le_bytes())?;
        rep.members.push(Member {
            path: e.name.clone(),
            bytes: (e.len != DIR).then_some(e.len),
        });
        if e.len == DIR {
            continue;
        }
        let mut src = File::open(&e.p).with_context(|| e.name.clone())?;
        let mut left = e.len;
        while left > 0 {
            tick(0.95 * done as f32 / rep.raw.max(1) as f32, &e.name)?;
            let n = left.min(CHUNK as u64) as usize;
            src.read_exact(&mut b[..n])?;
            z.write_all(&b[..n])?;
            left -= n as u64;
            done += n as u64
        }
        ensure!(
            src.read(&mut b[..1])? == 0 && src.metadata()?.modified()? == e.time,
            "Файл изменился: {}",
            e.name
        );
    }
    tick(0.95, "Завершение сжатия")?;
    z.finish()?.flush()?;
    let end = f.stream_position()?;
    let sum = digest(f, end, tick, 0.96, 0.04)?;
    f.write_all(&sum)?;
    f.sync_all()?;
    rep.packed = end + 32;
    tick(1., "Сохранение архива")?;
    tmp.persist_noclobber(target)?;
    Ok(rep)
}
fn bytes<const N: usize>(r: &mut dyn Read) -> Result<[u8; N]> {
    let mut b = [0; N];
    r.read_exact(&mut b)?;
    Ok(b)
}
fn num(r: &mut dyn Read) -> Result<u32> {
    Ok(u32::from_le_bytes(bytes(r)?))
}
fn old_block(r: &mut dyn Read, n: usize) -> Result<Vec<u8>> {
    let method = bytes::<1>(r)?[0];
    let m = num(r)? as usize;
    ensure!(m > 0 && m <= n, "Ошибка размера блока");
    let mut b = vec![0; m];
    r.read_exact(&mut b)?;
    let mut out = Vec::with_capacity(n);
    match method {
        0 => out = b,
        2 => {
            flate2::read::DeflateDecoder::new(&b[..])
                .take(n as u64 + 1)
                .read_to_end(&mut out)?;
        }
        1 => {
            let mut p = &b[..];
            while !p.is_empty() {
                let tag = bytes::<1>(&mut p)?[0] as usize;
                if tag < 128 {
                    ensure!(p.len() > tag && out.len() + tag < n, "Ошибка блока");
                    out.extend_from_slice(&p[..=tag]);
                    p = &p[tag + 1..]
                } else {
                    let triple = |s: &mut &[u8]| -> Result<usize> {
                        let [a, b, c] = bytes(s)?;
                        Ok(u32::from_le_bytes([a, b, c, 0]) as usize)
                    };
                    let d = triple(&mut p)?;
                    let k = if tag == 255 {
                        triple(&mut p)?
                    } else {
                        tag - 123
                    };
                    ensure!(
                        d > 0 && d <= out.len() && k >= 5 && k + out.len() <= n,
                        "Ошибка ссылки"
                    );
                    for _ in 0..k {
                        out.push(out[out.len() - d])
                    }
                }
            }
        }
        _ => bail!("Неизвестный метод"),
    }
    ensure!(out.len() == n, "Неполный блок");
    Ok(out)
}
pub fn unpack(archive: &Path, parent: Option<&Path>, tick: &mut Tick) -> Result<Report> {
    let mut f = File::open(archive)?;
    let packed = f.metadata()?.len();
    ensure!(packed >= 44, "Слишком короткий архив");
    let magic = bytes::<8>(&mut f)?;
    let old = &magic == OLD;
    ensure!(old || &magic == MAGIC, "Нужен архив NATI v2 или v3");
    let sum = digest(&mut f, packed - 32, tick, 0., 0.22)?;
    ensure!(
        sum == bytes(&mut f)?,
        "Архив повреждён. SHA-256 не совпадает"
    );
    f.rewind()?;
    let mut input = BufReader::new(f.take(packed - 32));
    bytes::<8>(&mut input)?;
    let mut r: Box<dyn Read> = if old {
        Box::new(&mut input)
    } else {
        let dict = num(&mut input)?;
        ensure!((4096..=1 << 26).contains(&dict), "Неверный размер словаря");
        Box::new(BufReader::new(Lzma2Reader::new(&mut input, dict, None)))
    };
    let count = num(&mut r)?;
    ensure!((1..=500000).contains(&count), "Неверное число объектов");
    let stage = parent.map(tempfile::tempdir_in).transpose()?;
    let mut rep = Report {
        packed,
        path: archive.into(),
        ..Default::default()
    };
    let mut b = vec![0; CHUNK];
    let mut seen = HashSet::new();
    let mut dirs = HashSet::new();
    let mut metadata = 0;
    for i in 0..count {
        let length = num(&mut r)? as usize;
        metadata += length;
        ensure!(
            length <= 32768 && metadata <= 64 * CHUNK,
            "Превышен лимит имён"
        );
        let mut name = vec![0; length];
        r.read_exact(&mut name)?;
        let name = String::from_utf8(name)?;
        safe(&name)?;
        ensure!(seen.insert(name.to_lowercase()), "Конфликт имён");
        if let Some((dir, _)) = name.rsplit_once('/') {
            ensure!(dirs.contains(dir), "Нет родительской папки")
        }
        let len = u64::from_le_bytes(bytes(&mut r)?);
        let time = u64::from_le_bytes(bytes(&mut r)?);
        if i % 128 == 0 {
            tick(0.22 + 0.78 * i as f32 / count as f32, &name)?;
        }
        rep.members.push(Member {
            path: name.clone(),
            bytes: (len != DIR).then_some(len),
        });
        let path = stage.as_ref().map(|t| t.path().join(&name));
        if len == DIR {
            if let Some(p) = path {
                fs::create_dir(p)?
            }
            dirs.insert(name);
            continue;
        }
        ensure!(len <= MAX - rep.raw, "Лимит 1 ТиБ");
        rep.raw += len;
        rep.files += 1;

        let mut out = path.map(File::create_new).transpose()?;
        let mut left = len;
        while left > 0 {
            tick(
                0.22 + 0.78 * (i as f32 + 1. - left as f32 / len as f32) / count as f32,
                &name,
            )?;
            let n = left.min(if old { 4194304 } else { CHUNK as u64 }) as usize;
            if old {
                let data = old_block(&mut r, n)?;
                if let Some(f) = &mut out {
                    f.write_all(&data)?
                }
            } else {
                r.read_exact(&mut b[..n])?;
                if let Some(f) = &mut out {
                    f.write_all(&b[..n])?
                }
            }
            left -= n as u64;
        }
        if let Some(f) = out {
            let ns = if old {
                time.saturating_sub(621355968000000000).saturating_mul(100)
            } else {
                time
            };
            f.set_modified(UNIX_EPOCH + Duration::from_nanos(ns))?
        }
    }
    ensure!(r.read(&mut b[..1])? == 0, "Лишние данные");
    drop(r);
    ensure!(input.read(&mut b[..1])? == 0, "Лишние блоки");
    tick(1., "Завершение проверки")?;
    if let (Some(t), Some(base)) = (stage, parent) {
        let stem = archive.file_stem().context("Нет имени")?.to_string_lossy();
        let mut target = base.join(format!("{stem}_NATI"));
        let mut k = 1;
        while target.try_exists()? {
            target = base.join(format!("{stem}_NATI ({k})"));
            k += 1
        }
        fs::rename(t.path(), &target)?;
        rep.path = target;
    }
    Ok(rep)
}
