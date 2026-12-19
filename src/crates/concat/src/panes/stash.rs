// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors
// SPDX-FileCopyrightText: 2026 MyVideomaker (versão Duet)

//! MyVideomaker's own shelves of pictures and videos: the Stickers page's
//! shapes of the user's own, and the Overlays page.
//!
//! Each shelf reads two folders. The kit is the starter library that ships
//! beside the program, in `biblioteca/<shelf>/` next to the executable,
//! written in the repository's `biblioteca/` folder and carried into every
//! build. Mine is the user's own, in the app's data folder, under
//! `biblioteca/<shelf>/`: a file comes in by the page's Add button and is
//! copied there, and stays for every project. A card's click lays the file
//! at the playhead on the lowest lane free for it, a new lane on top when
//! none is, the way a sound from the Audio page is laid: copied into the
//! project's folder and imported into the bin first.
//!
//! A card is named `<shelf>/<origin>/<file name>`: the shelf's folder,
//! `kit` or `mine`, and the file. A file name holds no `/`, so the three
//! come apart again.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use slint::SharedString;

use crate::i18n::{t, tf};
use crate::studio::Studio;
use crate::ui::CatalogueEntryData;

/// The pictures a shelf takes.
pub const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];

/// The pictures and videos the Overlays shelf takes.
pub const PICTURES_AND_VIDEOS: [&str; 10] = [
    "png", "jpg", "jpeg", "webp", "gif", "mp4", "mov", "webm", "mkv", "m4v",
];

/// One of the two shelves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shelf {
    /// The Stickers page's shapes of the user's own.
    Shapes,
    /// The Overlays page.
    Overlays,
}

impl Shelf {
    /// The shelf the interface's number names: 0 shapes, 1 overlays.
    pub fn from_index(index: i32) -> Shelf {
        if index == 1 {
            Shelf::Overlays
        } else {
            Shelf::Shapes
        }
    }

    /// The folder's name, in the starter library and in the data folder,
    /// and the first part of a card's id.
    pub fn folder(self) -> &'static str {
        match self {
            Shelf::Shapes => "formas",
            Shelf::Overlays => "overlays",
        }
    }

    /// The files the shelf takes, by extension, lower-case.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Shelf::Shapes => &PICTURES,
            Shelf::Overlays => &PICTURES_AND_VIDEOS,
        }
    }

    fn from_folder(folder: &str) -> Option<Shelf> {
        match folder {
            "formas" => Some(Shelf::Shapes),
            "overlays" => Some(Shelf::Overlays),
            _ => None,
        }
    }

    fn index(self) -> usize {
        match self {
            Shelf::Shapes => 0,
            Shelf::Overlays => 1,
        }
    }
}

/// Whether `path` is a picture, by its extension.
fn is_picture(path: &Path) -> bool {
    extension_of(path).is_some_and(|extension| PICTURES.contains(&extension.as_str()))
}

fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
}

/// Whether `shelf` takes `path`, by its extension.
pub fn takes(shelf: Shelf, path: &Path) -> bool {
    extension_of(path).is_some_and(|extension| shelf.extensions().contains(&extension.as_str()))
}

/// Copies `source` into `dir`, under its own name or, when a file of that
/// name is there already, a numbered one. Returns where it went.
pub fn copy_in(dir: &Path, source: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir)
        .map_err(|error| format!("could not create {}: {error}", dir.display()))?;
    let stem = source
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_owned());
    let extension = source
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    let mut target = dir.join(format!("{stem}{extension}"));
    let mut n = 2;
    while target.exists() {
        target = dir.join(format!("{stem} {n}{extension}"));
        n += 1;
    }
    std::fs::copy(source, &target).map_err(|error| {
        format!(
            "could not copy {} into {}: {error}",
            source.display(),
            dir.display()
        )
    })?;
    Ok(target)
}

/// The two shelves: where their folders are, and their cards as last read.
#[derive(Default)]
pub struct StashPane {
    /// The user's own folders, by shelf: `<data>/biblioteca/<shelf>`.
    mine: [PathBuf; 2],
    /// The starter library's folders, beside the program, when it has one.
    kit: [Option<PathBuf>; 2],
    /// The cards, as last read from the folders.
    cards: [Vec<CatalogueEntryData>; 2],
    /// A picture's card art, by its path and when it was written, so a
    /// reread does not decode every picture again.
    art: RefCell<HashMap<PathBuf, (Option<SystemTime>, slint::Image)>>,
    /// Files are being copied in.
    pub importing: bool,
}

impl StashPane {
    /// The shelves as they are on this machine's disk.
    pub fn open(dirs: &concat_host::AppDirs) -> StashPane {
        let root = dirs.data.join("biblioteca");
        let beside = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("biblioteca")));
        let kit = |shelf: Shelf| {
            beside
                .as_ref()
                .map(|dir| dir.join(shelf.folder()))
                .filter(|dir| dir.is_dir())
        };
        let mut pane = StashPane {
            mine: [
                root.join(Shelf::Shapes.folder()),
                root.join(Shelf::Overlays.folder()),
            ],
            kit: [kit(Shelf::Shapes), kit(Shelf::Overlays)],
            ..StashPane::default()
        };
        pane.reread();
        pane
    }

    /// The user's own folder for `shelf`.
    pub fn mine_dir(&self, shelf: Shelf) -> PathBuf {
        self.mine[shelf.index()].clone()
    }

    /// The cards of `shelf`, as last read.
    pub fn cards(&self, shelf: Shelf) -> Vec<CatalogueEntryData> {
        self.cards[shelf.index()].clone()
    }

    /// Reads both shelves' folders again: the user's own first, newest
    /// first, then the starter library by name.
    pub fn reread(&mut self) {
        for shelf in [Shelf::Shapes, Shelf::Overlays] {
            let mut cards = Vec::new();
            let mine = self.mine[shelf.index()].clone();
            let mut files = files_in(shelf, &mine);
            files.sort_by_key(|(_, written)| std::cmp::Reverse(*written));
            for (path, written) in files {
                cards.push(self.card(shelf, "mine", &path, written));
            }
            if let Some(kit) = self.kit[shelf.index()].clone() {
                let mut files = files_in(shelf, &kit);
                files.sort_by(|(a, _), (b, _)| a.cmp(b));
                for (path, written) in files {
                    cards.push(self.card(shelf, "kit", &path, written));
                }
            }
            self.cards[shelf.index()] = cards;
        }
    }

    fn card(
        &self,
        shelf: Shelf,
        origin: &str,
        path: &Path,
        written: Option<SystemTime>,
    ) -> CatalogueEntryData {
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        CatalogueEntryData {
            id: format!("{}/{origin}/{file}", shelf.folder()).into(),
            name: display_name(path).into(),
            favourite: false,
            category: SharedString::new(),
            group: 0,
            description: SharedString::new(),
            art: self.art_of(path, written),
        }
    }

    /// A picture's own pixels as its card; a video has none, and its
    /// card shows the shelf's mark.
    fn art_of(&self, path: &Path, written: Option<SystemTime>) -> slint::Image {
        if !is_picture(path) {
            return slint::Image::default();
        }
        let mut art = self.art.borrow_mut();
        if let Some((seen, image)) = art.get(path)
            && *seen == written
        {
            return image.clone();
        }
        let image = slint::Image::load_from_path(path).unwrap_or_default();
        art.insert(path.to_owned(), (written, image.clone()));
        image
    }

    /// The file a card stands for, and the name it goes by.
    pub fn file_of(&self, card: &str) -> Option<(Shelf, String, PathBuf)> {
        let mut parts = card.splitn(3, '/');
        let shelf = Shelf::from_folder(parts.next()?)?;
        let origin = parts.next()?;
        let file = parts.next()?;
        if file.is_empty() || file.contains(['/', '\\']) || file.starts_with('.') {
            return None;
        }
        let dir = match origin {
            "mine" => self.mine[shelf.index()].clone(),
            "kit" => self.kit[shelf.index()].clone()?,
            _ => return None,
        };
        let path = dir.join(file);
        path.is_file().then(|| (shelf, display_name(&path), path))
    }
}

/// The files of `shelf`'s kind in `dir`, with when each was written.
fn files_in(shelf: Shelf, dir: &Path) -> Vec<(PathBuf, Option<SystemTime>)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && takes(shelf, path))
        .filter(|path| {
            !path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        })
        .map(|path| {
            let written = std::fs::metadata(&path)
                .and_then(|meta| meta.modified())
                .ok();
            (path, written)
        })
        .collect()
}

/// A file's name as a card shows it: without its extension, its dashes
/// and underscores as spaces.
fn display_name(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().replace(['-', '_'], " "))
        .unwrap_or_default()
}

impl Studio {
    /// The Add button of a shelf: the system's picker, for the files the
    /// shelf takes, copied in on a worker.
    pub fn stash_import(shelf: Shelf) {
        let (title, family) = match shelf {
            Shelf::Shapes => (t("stash.addShape"), t("stash.pictures")),
            Shelf::Overlays => (t("stash.addOverlay"), t("stash.picturesAndVideos")),
        };
        crate::host::pick_files_then(
            title,
            Some((family, shelf.extensions())),
            move |studio, _, _, paths| studio.stash_take(shelf, paths),
        );
    }

    /// Copies `paths` into `shelf`'s own folder on a worker, then reads
    /// the shelf again and says how many came in.
    pub fn stash_take(&mut self, shelf: Shelf, paths: Vec<PathBuf>) {
        let (taken, refused): (Vec<PathBuf>, Vec<PathBuf>) =
            paths.into_iter().partition(|path| takes(shelf, path));
        if let Some(path) = refused.first() {
            self.notify(&tf("stash.notTaken", &[&path.display().to_string()]), true);
        }
        if taken.is_empty() {
            return;
        }
        self.stash.importing = true;
        let dir = self.stash.mine_dir(shelf);
        crate::host::spawn_long(
            move || {
                taken
                    .iter()
                    .map(|path| copy_in(&dir, path))
                    .collect::<Vec<_>>()
            },
            |studio, _, _, results| {
                studio.stash.importing = false;
                let mut added = 0;
                for result in results {
                    match result {
                        Ok(_) => added += 1,
                        Err(error) => studio.notify(&error, true),
                    }
                }
                studio.stash.reread();
                if added == 1 {
                    studio.notify(&t("stash.addedOne"), false);
                } else if added > 1 {
                    studio.notify(&tf("stash.addedMany", &[&added]), false);
                }
            },
        );
    }

    /// A card clicked: its file laid at the playhead, on the lowest lane
    /// free for it, a new lane on top when none is.
    pub fn stash_add(&mut self, card: &str) {
        let Some((shelf, name, path)) = self.stash.file_of(card) else {
            return;
        };
        let start = f64::from(self.playhead.max(0.0));
        self.place_file(&name, &path, shelf.folder(), None, start);
    }

    /// Shows the user's own folder of `shelf` in the file manager, made
    /// first when it is not there yet, so files can be taken out or put in
    /// by hand.
    pub fn stash_open_folder(&mut self, shelf: Shelf) {
        let dir = self.stash.mine_dir(shelf);
        let result = std::fs::create_dir_all(&dir)
            .map_err(|error| error.to_string())
            .and_then(|()| crate::platform::open_link(&dir.to_string_lossy()));
        if let Err(error) = result {
            self.notify(&error, true);
        }
    }
}
