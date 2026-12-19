mod app_event;
mod line;

use std::fmt::Display;
use std::fs::{self, DirEntry, File, OpenOptions};
use std::io::{self, Write};
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, Once};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::error::CallbackError;
use crate::locking::lock;

pub use app_event::{AppEvent, record_app_event};

const FORMAT_VERSION: u32 = 1;
const EXTENSION: &str = "cj";
const PHONE_LIMITS: Limits = Limits {
    file_bytes: 1 << 20,
    total_bytes: 64 << 20,
};

static JOURNAL: Mutex<Option<Journal>> = Mutex::new(None);
static PANIC_HOOK: Once = Once::new();

pub fn record(code: &str, fields: &[&dyn Display]) {
    if let Some(journal) = lock(&JOURNAL).as_mut() {
        let _: io::Result<()> = journal.append(unix_millis(), code, fields);
    }
}

#[uniffi::export]
pub fn open_journal(directory: &str) -> Result<(), CallbackError> {
    let journal: Journal = Journal::open(PathBuf::from(directory), unix_millis(), PHONE_LIMITS)?;
    *lock(&JOURNAL) = Some(journal);
    PANIC_HOOK.call_once(record_panics);
    Ok(())
}

#[derive(Clone, Copy)]
struct Limits {
    file_bytes: u64,
    total_bytes: u64,
}

struct Journal {
    limits: Limits,
    directory: PathBuf,
    path: PathBuf,
    file: File,
    file_bytes: u64,
    last_unix_ms: u64,
}

impl Journal {
    fn open(directory: PathBuf, now: u64, limits: Limits) -> io::Result<Self> {
        fs::create_dir_all(&directory)?;
        let path: PathBuf = journal_files(&directory)?
            .pop()
            .filter(|latest: &PathBuf| file_size(latest) < limits.file_bytes)
            .unwrap_or_else(|| file_path(&directory, now));
        let mut journal: Self = Self {
            file: open_append(&path)?,
            file_bytes: file_size(&path),
            directory,
            path,
            last_unix_ms: now,
            limits,
        };
        journal.write_header(now)?;
        journal.prune()?;
        Ok(journal)
    }

    fn append(&mut self, now: u64, code: &str, fields: &[&dyn Display]) -> io::Result<()> {
        if self.file_bytes >= self.limits.file_bytes {
            self.rotate(now)?;
        } else if now < self.last_unix_ms {
            self.write_header(now)?;
        }
        let delta_ms: u64 = now - self.last_unix_ms;
        self.last_unix_ms = now;
        self.write(&line::encode(delta_ms, code, fields))
    }

    fn rotate(&mut self, now: u64) -> io::Result<()> {
        self.path = file_path(&self.directory, now);
        self.file = open_append(&self.path)?;
        self.file_bytes = file_size(&self.path);
        self.write_header(now)?;
        self.prune()
    }

    fn write_header(&mut self, now: u64) -> io::Result<()> {
        self.last_unix_ms = now;
        self.write(&line::header(FORMAT_VERSION, now))
    }

    fn write(&mut self, text: &str) -> io::Result<()> {
        self.file.write_all(text.as_bytes())?;
        self.file_bytes += u64::try_from(text.len()).unwrap_or(u64::MAX);
        Ok(())
    }

    fn prune(&self) -> io::Result<()> {
        let files: Vec<PathBuf> = journal_files(&self.directory)?;
        let mut total_bytes: u64 = files.iter().map(|path: &PathBuf| file_size(path)).sum();
        for oldest in files.iter().filter(|path: &&PathBuf| **path != self.path) {
            if total_bytes <= self.limits.total_bytes {
                break;
            }
            total_bytes -= file_size(oldest);
            fs::remove_file(oldest)?;
        }
        Ok(())
    }
}

fn journal_files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(directory)?
        .filter_map(|entry: io::Result<DirEntry>| entry.ok().map(|entry: DirEntry| entry.path()))
        .filter(|path: &PathBuf| {
            path.extension()
                .is_some_and(|extension| extension == EXTENSION)
        })
        .collect();
    files.sort();
    Ok(files)
}

fn file_path(directory: &Path, unix_ms: u64) -> PathBuf {
    directory.join(format!("{unix_ms:013}.{EXTENSION}"))
}

fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |metadata: fs::Metadata| metadata.len())
}

fn open_append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

fn record_panics() {
    let previous: Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send> = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic: &PanicHookInfo<'_>| {
        if let Ok(mut journal) = JOURNAL.try_lock()
            && let Some(journal) = journal.as_mut()
        {
            let _: io::Result<()> = journal.append(unix_millis(), "P", &[panic]);
        }
        previous(panic);
    }));
}

pub(crate) fn unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed: Duration| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_LIMITS: Limits = Limits {
        file_bytes: 40,
        total_bytes: 100,
    };

    fn empty_directory(name: &str) -> io::Result<PathBuf> {
        let directory: PathBuf =
            std::env::temp_dir().join(format!("callback-journal-{}-{name}", std::process::id()));
        if directory.exists() {
            fs::remove_dir_all(&directory)?;
        }
        Ok(directory)
    }

    #[test]
    fn reopening_appends_to_the_latest_file_after_a_header() -> io::Result<()> {
        let directory: PathBuf = empty_directory("reopen")?;
        Journal::open(directory.clone(), 1_000, PHONE_LIMITS)?.append(1_036, "k", &[&19])?;
        Journal::open(directory.clone(), 2_000, PHONE_LIMITS)?.append(1_500, "o", &[])?;
        let files: Vec<PathBuf> = journal_files(&directory)?;
        assert_eq!(files.len(), 1);
        assert_eq!(
            fs::read_to_string(&files[0])?,
            "@ 1 1000\n10 k 19\n@ 1 2000\n@ 1 1500\n0 o\n"
        );
        fs::remove_dir_all(directory)
    }

    #[test]
    fn full_files_rotate_and_the_oldest_are_pruned() -> io::Result<()> {
        let directory: PathBuf = empty_directory("rotate")?;
        let mut journal: Journal = Journal::open(directory.clone(), 0, TEST_LIMITS)?;
        for second in 1..=20_u64 {
            journal.append(second * 1_000, "k", &[&"padding"])?;
        }
        let files: Vec<PathBuf> = journal_files(&directory)?;
        assert!(files.len() > 1);
        assert!(!files.contains(&file_path(&directory, 0)));
        assert_eq!(files.last(), Some(&journal.path));
        fs::remove_dir_all(directory)
    }
}
