use super::{PARALLEL_DOWNLOAD_MAX_PARTS, ParallelDownloadPlan, split_download_ranges};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::{Duration, SystemTime},
};

const MAX_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_ENTRIES: usize = 8;
const MAX_IDLE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

// The scope's ToolLock excludes other processes. This mutex serializes GC and
// admission among this command's parallel downloads. Reserve their maximum size.
static ACTIVE: LazyLock<Mutex<HashMap<PathBuf, u64>>> = LazyLock::new(Mutex::default);

pub(in crate::command::tool) fn collect_download_checkpoints(root: &Path) -> io::Result<()> {
    let active = ACTIVE.lock().unwrap();
    collect(root, &active, None, SystemTime::now()).map(|_| ())
}

pub(super) struct DownloadCheckpoint {
    pub(super) path: PathBuf,
}

impl DownloadCheckpoint {
    pub(super) fn open(
        path: &Path,
        digest: &str,
        plan: ParallelDownloadPlan,
    ) -> io::Result<Option<Self>> {
        let root = path
            .parent()
            .ok_or_else(|| io::Error::other("missing checkpoint parent"))?;
        let identity = format!("{digest} {} {}", plan.total_bytes, plan.parts);
        let reservation = plan.total_bytes.saturating_add(identity.len() as u64);
        let mut active = ACTIVE.lock().unwrap();
        if active.contains_key(path)
            || !collect(root, &active, Some((path, reservation)), SystemTime::now())?
        {
            return Ok(None);
        }
        let marker = path.join("identity");
        if path.try_exists()? && fs::read_to_string(&marker)? != identity {
            fs::remove_dir_all(path)?;
        }
        if path.try_exists()? {
            fs::File::options()
                .write(true)
                .open(marker)?
                .set_modified(SystemTime::now())?;
        } else {
            fs::create_dir_all(path)?;
            fs::write(marker, identity)?;
        }
        active.insert(path.to_owned(), reservation);
        Ok(Some(Self {
            path: path.to_owned(),
        }))
    }
}

impl Drop for DownloadCheckpoint {
    fn drop(&mut self) {
        ACTIVE.lock().unwrap().remove(&self.path);
    }
}

struct IdleCheckpoint {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
}

// Called with ACTIVE locked. Both the incoming and active files may grow to
// their full size; idle checkpoints cost only the bytes already on disk.
fn collect(
    root: &Path,
    active: &HashMap<PathBuf, u64>,
    incoming: Option<(&Path, u64)>,
    now: SystemTime,
) -> io::Result<bool> {
    let mut count = usize::from(incoming.is_some());
    let mut bytes = incoming.map_or(0, |(_, bytes)| bytes);
    for (path, reserved) in active {
        if path.parent() == Some(root) {
            count += 1;
            bytes = bytes.saturating_add(*reserved);
        }
    }
    if count > MAX_ENTRIES || bytes > MAX_BYTES {
        return Ok(false);
    }

    match fs::symlink_metadata(root) {
        Ok(meta) if !meta.is_dir() => {
            return Err(io::Error::other("checkpoint root is not a directory"));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(e) => return Err(e),
        Ok(_) => {}
    }
    let mut idle = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if active.contains_key(&path) {
            continue;
        }
        if !entry.file_type()?.is_dir() {
            // Older versions left <tool>.lock here even after a successful update.
            fs::remove_file(path)?;
            continue;
        }
        let Some((size, modified)) = inspect(&path)? else {
            fs::remove_dir_all(path)?;
            continue;
        };
        if now.duration_since(modified).unwrap_or_default() >= MAX_IDLE {
            fs::remove_dir_all(path)?;
            continue;
        }
        if incoming.is_some_and(|(target, _)| target == path) {
            continue;
        }
        count += 1;
        bytes = bytes.saturating_add(size);
        idle.push(IdleCheckpoint {
            path,
            bytes: size,
            modified,
        });
    }

    idle.sort_unstable_by(|a, b| {
        a.modified
            .cmp(&b.modified)
            .then_with(|| a.path.cmp(&b.path))
    });
    for entry in idle {
        if count <= MAX_ENTRIES && bytes <= MAX_BYTES {
            break;
        }
        fs::remove_dir_all(entry.path)?;
        count -= 1;
        bytes -= entry.bytes;
    }
    Ok(true)
}

// Validate the existing on-disk layout before reusing it or charging it to the
// budget. A killed process can leave an empty directory or incomplete marker.
fn inspect(path: &Path) -> io::Result<Option<(u64, SystemTime)>> {
    let marker = path.join("identity");
    let meta = match fs::symlink_metadata(&marker) {
        Ok(meta) if meta.is_file() && meta.len() <= 128 => meta,
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let raw = fs::read(&marker)?;
    let plan = std::str::from_utf8(&raw).ok().and_then(|s| {
        let mut fields = s.split(' ');
        if fields.next()?.is_empty() {
            return None;
        }
        let total_bytes = fields.next()?.parse().ok()?;
        let parts = fields.next()?.parse().ok()?;
        (fields.next().is_none()
            && (1..=PARALLEL_DOWNLOAD_MAX_PARTS).contains(&parts)
            && total_bytes >= parts as u64
            && total_bytes <= MAX_BYTES - meta.len())
        .then_some(ParallelDownloadPlan { total_bytes, parts })
    });
    let Some(plan) = plan else {
        return Ok(None);
    };
    let part_sizes: HashMap<_, _> = split_download_ranges(plan)
        .into_iter()
        .map(|range| (range.part_name(), range.end - range.start + 1))
        .collect();
    let mut modified = meta.modified()?;
    let mut bytes = meta.len();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "identity" {
            continue;
        }
        let Some(max_size) = name.to_str().and_then(|name| part_sizes.get(name)) else {
            return Ok(None);
        };
        let part = entry.metadata()?;
        if !part.is_file() || part.len() > *max_size {
            return Ok(None);
        }
        modified = modified.max(part.modified()?);
        bytes = bytes.saturating_add(part.len());
    }
    Ok((bytes > meta.len()).then_some((bytes, modified)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::tool::source::{unique_temp_dir, unregister_temp_dir};

    struct Cache(PathBuf);

    impl Cache {
        fn new() -> Self {
            Self(unique_temp_dir("za-test-checkpoint-gc").unwrap())
        }

        fn seed(&self, name: &str, bytes: u64, modified: SystemTime) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir(&path).unwrap();
            let marker = path.join("identity");
            fs::write(&marker, format!("test {bytes} 1")).unwrap();
            fs::File::options()
                .write(true)
                .open(marker)
                .unwrap()
                .set_modified(modified)
                .unwrap();
            let part = fs::File::create(path.join(format!("0-{}.part", bytes - 1))).unwrap();
            part.set_len(bytes).unwrap();
            part.set_modified(modified).unwrap();
            path
        }
    }

    impl Drop for Cache {
        fn drop(&mut self) {
            unregister_temp_dir(&self.0);
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn expires_idle_checkpoints_and_orphans_but_uses_last_part_write() {
        let cache = Cache::new();
        let now = SystemTime::now();
        let stale = now - MAX_IDLE - Duration::from_secs(1);
        let expired = cache.seed("old", 8, stale);
        let fresh = cache.seed("codex", 8, stale);
        fs::File::options()
            .write(true)
            .open(fresh.join("0-7.part"))
            .unwrap()
            .set_modified(now)
            .unwrap();
        fs::write(cache.0.join("old.lock"), "").unwrap();
        fs::create_dir(cache.0.join("unfinished")).unwrap();
        collect_download_checkpoints(&cache.0).unwrap();
        assert!(!expired.exists());
        assert!(fresh.join("0-7.part").exists());
        assert_eq!(fs::read_dir(&cache.0).unwrap().count(), 1);
    }

    #[test]
    fn evicts_oldest_first_for_count_and_total_bytes() {
        let cache = Cache::new();
        let now = SystemTime::now();
        for i in 0..=MAX_ENTRIES {
            cache.seed(
                &format!("tool-{i}"),
                32,
                now - Duration::from_secs(i as u64),
            );
        }
        collect_download_checkpoints(&cache.0).unwrap();
        assert!(!cache.0.join(format!("tool-{MAX_ENTRIES}")).exists());
        assert_eq!(fs::read_dir(&cache.0).unwrap().count(), MAX_ENTRIES);

        // Admission reserves the full incoming transfer even before its first byte.
        let target = cache.0.join("large");
        let plan = ParallelDownloadPlan {
            total_bytes: MAX_BYTES - 128,
            parts: 4,
        };
        let guard = DownloadCheckpoint::open(&target, "test", plan)
            .unwrap()
            .unwrap();
        assert!(cache.0.join("tool-0").is_dir());
        assert!(cache.0.join("tool-1").is_dir());
        assert!(!cache.0.join("tool-2").exists());
        assert_eq!(fs::read_dir(&cache.0).unwrap().count(), 3);

        // A competing download cannot borrow bytes reserved for the active writer.
        let other = cache.0.join("other");
        let competing = ParallelDownloadPlan {
            total_bytes: 512,
            parts: 2,
        };
        assert!(
            DownloadCheckpoint::open(&other, "test", competing)
                .unwrap()
                .is_none()
        );
        collect_download_checkpoints(&cache.0).unwrap();
        assert!(target.join("identity").exists());
        assert!(!other.exists());
        drop(guard);
        collect_download_checkpoints(&cache.0).unwrap();
        assert!(!target.exists()); // zero-byte interrupted transfer
    }

    #[test]
    fn oversized_request_keeps_useful_progress_and_creates_no_checkpoint() {
        let cache = Cache::new();
        let useful = cache.seed("codex", 32, SystemTime::now());
        let other = cache.0.join("oversized");
        let plan = ParallelDownloadPlan {
            total_bytes: MAX_BYTES + 1,
            parts: 4,
        };
        assert!(
            DownloadCheckpoint::open(&other, "test", plan)
                .unwrap()
                .is_none()
        );
        assert!(useful.join("0-31.part").exists());
        assert!(!other.exists());
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_does_not_follow_symlinks() {
        use std::os::unix::fs::symlink;
        let cache = Cache::new();
        let outside = Cache::new();
        let data = outside.seed("keep", 8, SystemTime::now());
        symlink(&data, cache.0.join("linked")).unwrap();
        let bad = cache.seed("bad", 8, SystemTime::now());
        fs::remove_file(bad.join("0-7.part")).unwrap();
        symlink(data.join("0-7.part"), bad.join("0-7.part")).unwrap();
        collect_download_checkpoints(&cache.0).unwrap();
        assert_eq!(fs::read_dir(&cache.0).unwrap().count(), 0);
        assert_eq!(fs::metadata(data.join("0-7.part")).unwrap().len(), 8);
    }
}
