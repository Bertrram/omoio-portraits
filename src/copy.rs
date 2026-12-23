//! A game's files, by their paths, read whole or in part, from a .wua or
//! from a game folder. The archives in them are listed from their first and
//! last bytes, so only what is wanted of one is read.

use crate::{pak, wua};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// The folders of a game folder that hold the game's own files: a Wii U
/// game's code, content and meta, a PS3 game's PS3_GAME, and a Wii game's
/// files as Dolphin's own tool copies them, in DATA or the files folder in
/// it. Anything else in the folder isn't the game's and is left alone.
const GAME_FOLDERS: [&str; 6] = ["code", "content", "meta", "PS3_GAME", "DATA", "files"];

/// The game's files, from a .wua or from a game folder.
pub struct Copy {
    pub wua: Option<(wua::Archive, Vec<wua::Entry>)>,
    folder: PathBuf,
    /// Each file's path, with `/` between folders, and its size.
    pub files: Vec<(String, u64)>,
}

impl Copy {
    pub fn open(game: &Path) -> Result<Self, String> {
        if game.is_dir() {
            let folder = super::game_folder(game).to_path_buf();
            let mut files = Vec::new();
            for inside in GAME_FOLDERS {
                walk(&folder, inside, &mut files, 0);
            }
            if files.is_empty() {
                return Err("Couldn't find a game's files in this folder.".to_string());
            }
            files.sort();
            return Ok(Copy { wua: None, folder, files });
        }
        let archive = wua::Archive::open(game)?;
        let mut entries = archive.files();
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let files = entries.iter().map(|entry| (entry.path.clone(), entry.size)).collect();
        Ok(Copy { wua: Some((archive, entries)), folder: PathBuf::new(), files })
    }

    /// `length` bytes of file `index` from `from`, fewer where it ends.
    pub fn read(&mut self, index: usize, from: u64, length: u64) -> Result<Vec<u8>, String> {
        if let Some((archive, entries)) = &mut self.wua {
            return archive.read_range(&entries[index], from, length);
        }
        let unreadable = |_| "Couldn't read one of the game's files.".to_string();
        let mut file = File::open(self.folder.join(&self.files[index].0)).map_err(unreadable)?;
        file.seek(SeekFrom::Start(from)).map_err(unreadable)?;
        let mut bytes = Vec::new();
        file.take(length).read_to_end(&mut bytes).map_err(unreadable)?;
        Ok(bytes)
    }

    pub fn whole(&mut self, index: usize) -> Result<Vec<u8>, String> {
        self.read(index, 0, self.files[index].1)
    }
}

/// Every file under `inside`, a folder of `root`. Links are passed over, so
/// a folder that leads back into itself can't keep the walk going.
fn walk(root: &Path, inside: &str, files: &mut Vec<(String, u64)>, depth: usize) {
    if depth > 32 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root.join(inside)) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = format!("{inside}/{}", entry.file_name().to_string_lossy());
        if kind.is_dir() {
            walk(root, &path, files, depth + 1);
        } else if kind.is_file() {
            files.push((path, entry.metadata().map_or(0, |data| data.len())));
        }
    }
}

/// The archive's files, listed from its first bytes and its names, which
/// are at its end. `None` when it doesn't open here.
pub fn list(copy: &mut Copy, index: usize, start: &[u8]) -> Option<Vec<pak::PakFile>> {
    let head = pak::Head::read(start).ok()?;
    let length = copy.files[index].1;
    if head.length() as u64 > length {
        return None;
    }
    let start = copy.read(index, 0, head.length() as u64).ok()?;
    // An archive with no files may end before where its names would start.
    let names = match length.checked_sub(head.names as u64) {
        Some(rest) => copy.read(index, head.names as u64, rest).ok()?,
        None => Vec::new(),
    };
    head.files(&start, &names).ok()
}
