//! The folder the pictures are written into, how many went in, and which
//! were left out. A damaged picture is no reason to lose the others, so it
//! is passed over and said so at the end, `skipped <name> <why>`: the name a
//! picture would have been written under, without `.png`, and a sentence.
//! Where even whose picture it is doesn't read, it is the name of the game's
//! own file instead. Only a folder that can't be written to stops a read.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// A picture as RGBA, top row first, with its width and height.
pub type Shown = (Vec<u8>, usize, usize);

pub struct Output {
    folder: PathBuf,
    written: HashSet<String>,
    count: usize,
    skipped: Vec<(String, String)>,
}

impl Output {
    pub fn new(folder: &Path) -> Self {
        Output { folder: folder.to_path_buf(), written: HashSet::new(), count: 0, skipped: Vec::new() }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn make_folder(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.folder).map_err(|_| "Couldn't make the folder for the pictures.".to_string())
    }

    /// Writes a picture as `<name>.png`, or notes why there is none, and says
    /// which of the two.
    pub fn add(&mut self, name: &str, picture: Result<Shown, String>) -> Result<bool, String> {
        self.add_same(&[name.to_string()], picture)?;
        Ok(self.has(name))
    }

    /// The same for a picture that goes under every one of `names`.
    pub fn add_same(&mut self, names: &[String], picture: Result<Shown, String>) -> Result<(), String> {
        for name in names {
            match &picture {
                Ok((rgba, width, height)) => {
                    super::write(&self.folder.join(format!("{name}.png")), *width, *height, rgba)?;
                    self.written.insert(name.clone());
                    self.count += 1;
                }
                Err(why) => self.skip(name, why),
            }
        }
        Ok(())
    }

    pub fn skip(&mut self, name: &str, why: &str) {
        if !self.skipped.iter().any(|(skipped, _)| skipped == name) {
            self.skipped.push((name.to_string(), why.to_string()));
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.written.contains(name)
    }

    /// How many pictures were written.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The pictures left out and why, without those the game keeps twice and
    /// whose other one was written.
    pub fn skipped(&self) -> impl Iterator<Item = (&str, &str)> {
        self.skipped.iter().filter(|(name, _)| !self.has(name)).map(|(name, why)| (name.as_str(), why.as_str()))
    }
}
