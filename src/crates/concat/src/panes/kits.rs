// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors
// SPDX-FileCopyrightText: 2026 MyVideomaker (versão Duet)

//! MyVideomaker's brand kits: a brand's colours and fonts, laid over a
//! project's titles, captions, shapes and backgrounds in one edit - the
//! whole project, the video (the timeline showing), or the items picked.
//!
//! Two kits come with the program, TDAH Nutri and NB Lab, with the colours
//! and fonts of the videomaker's own kits. The user's kits are JSON files
//! in the config folder's `kits/`: one is written from a title styled by
//! hand (its words name the kit), and the folder can be opened to rename,
//! copy or take out a kit by hand.
//!
//! A kit changes how things look and never what they say or where they
//! sit: a title keeps its words, its size, its place and its motion; it
//! takes the kit's font, colours, outline, plate and casing.

use std::path::{Path, PathBuf};

use concat_doc::commands::{Command, ItemPatch};
use concat_doc::model::{
    Background, CaptionLook, Color, Content, ItemId, LaneId, SequenceId, TextCase, Title,
};
use serde::{Deserialize, Serialize};
use slint::{ModelRc, VecModel};

use crate::doc_view;
use crate::i18n::{t, tf};
use crate::studio::Studio;
use crate::ui::KitCardData;

/// Where a kit is laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every timeline of the project.
    Project,
    /// The timeline showing.
    Video,
    /// The items picked on the timeline.
    Selection,
}

impl Scope {
    /// The scope the interface's number names: 0 the project, 1 the video,
    /// 2 the items picked.
    pub fn from_index(index: i32) -> Scope {
        match index {
            0 => Scope::Project,
            1 => Scope::Video,
            _ => Scope::Selection,
        }
    }
}

/// How a title wears the kit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Lettering {
    /// The family, as CSS names one.
    pub font: String,
    /// The weight, 100 to 900.
    pub weight: f64,
    /// The words' colour, `#RRGGBB`.
    pub color: String,
    /// The outline's colour, or empty for none.
    pub outline: String,
    /// A plate behind the words, or empty for none.
    pub plate: String,
    /// The words drawn in capitals.
    pub capitals: bool,
    /// A drop shadow.
    pub shadow: bool,
}

impl Default for Lettering {
    fn default() -> Self {
        Lettering {
            font: "Nunito".to_owned(),
            weight: 700.0,
            color: "#FFFFFF".to_owned(),
            outline: String::new(),
            plate: String::new(),
            capitals: false,
            shadow: false,
        }
    }
}

/// One brand's look.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Kit {
    /// Stable: the file's name without `.json` for a kit of the user's.
    pub id: String,
    /// What the card shows.
    pub name: String,
    /// The brand's colours, `#RRGGBB`: main, highlight, background, text,
    /// extra. The card shows them in this order.
    pub colors: Vec<String>,
    /// The titles' look.
    pub title: Lettering,
    /// The captions' look.
    pub caption: Lettering,
    /// The colour of the word being said in a caption that marks it, or
    /// empty to leave it.
    pub spoken: String,
    /// A shape's inside, or empty to leave it.
    pub shape_fill: String,
    /// A shape's outline, or empty to leave it.
    pub shape_outline: String,
    /// What fills a video's frame behind its pictures, or empty to leave it.
    pub background: String,
}

/// The kits that come with the program: the videomaker's two.
pub fn built_in() -> Vec<Kit> {
    vec![
        Kit {
            id: "tdah-nutri".to_owned(),
            name: "TDAH Nutri".to_owned(),
            colors: hexes(&["#F5926C", "#F0E09E", "#FDF2F1", "#515460", "#C6CBDF"]),
            title: Lettering {
                font: "Nunito".to_owned(),
                weight: 900.0,
                color: "#FFFFFF".to_owned(),
                outline: String::new(),
                plate: "#F5926C".to_owned(),
                capitals: false,
                shadow: false,
            },
            caption: Lettering {
                font: "Nunito".to_owned(),
                weight: 900.0,
                color: "#FFFFFF".to_owned(),
                outline: "#515460".to_owned(),
                plate: String::new(),
                capitals: false,
                shadow: false,
            },
            spoken: "#F0E09E".to_owned(),
            shape_fill: "#F5926C".to_owned(),
            shape_outline: "#515460".to_owned(),
            background: "#FDF2F1".to_owned(),
        },
        Kit {
            id: "nb-lab".to_owned(),
            name: "NB Lab".to_owned(),
            colors: hexes(&["#324CA8", "#FFBD59", "#05050B", "#F2F3F8", "#9673A6"]),
            title: Lettering {
                font: "Poppins".to_owned(),
                weight: 700.0,
                color: "#FFFFFF".to_owned(),
                outline: String::new(),
                plate: "#324CA8".to_owned(),
                capitals: true,
                shadow: false,
            },
            caption: Lettering {
                font: "Poppins".to_owned(),
                weight: 700.0,
                color: "#FFFFFF".to_owned(),
                outline: "#000000".to_owned(),
                plate: String::new(),
                capitals: true,
                shadow: false,
            },
            spoken: "#FFBD59".to_owned(),
            shape_fill: "#324CA8".to_owned(),
            shape_outline: "#FFBD59".to_owned(),
            background: "#05050B".to_owned(),
        },
    ]
}

fn hexes(list: &[&str]) -> Vec<String> {
    list.iter().map(|hex| (*hex).to_owned()).collect()
}

/// `#RRGGBB` as a colour, or none for anything else, an empty text
/// included.
pub fn color_of(hex: &str) -> Option<Color> {
    let digits = hex.trim().strip_prefix('#')?;
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(Color::rgb(byte(0)?, byte(2)?, byte(4)?))
}

/// A colour as `#RRGGBB`.
pub fn hex_of(color: Color) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b)
}

/// `title` in `lettering`: its words, size, place, wrapping, runs, timed
/// words and word looks kept, and its font, colours, outline, plate,
/// casing and shadow the kit's.
pub fn dress(title: &Title, lettering: &Lettering, spoken: &str) -> Title {
    let mut out = title.clone();
    if !lettering.font.trim().is_empty() {
        out.font_family = lettering.font.trim().to_owned();
    }
    if lettering.weight >= 100.0 {
        out.font_weight = lettering.weight.clamp(100.0, 900.0);
    }
    if let Some(color) = color_of(&lettering.color) {
        out.color = color;
    }
    match color_of(&lettering.outline) {
        Some(color) => {
            out.stroke_color = color;
            if out.stroke_width <= 0.0 {
                out.stroke_width = 0.008;
            }
        }
        None => out.stroke_width = 0.0,
    }
    out.plate = color_of(&lettering.plate);
    out.case = if lettering.capitals {
        TextCase::Upper
    } else {
        TextCase::Original
    };
    out.shadow = lettering.shadow;
    if let (Some(looks), Some(color)) = (out.word_looks.as_mut(), color_of(spoken)) {
        looks.spoken.color = Some(color);
    }
    out
}

/// A kit read off a title styled by hand: its words name the kit, and its
/// font and colours are the kit's for titles and captions alike.
pub fn from_title(title: &Title, id: String) -> Kit {
    let name = title
        .content
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.chars().take(40).collect::<String>())
        .unwrap_or_default();
    let lettering = Lettering {
        font: title.font_family.clone(),
        weight: title.font_weight,
        color: hex_of(title.color),
        outline: if title.stroke_width > 0.0 {
            hex_of(title.stroke_color)
        } else {
            String::new()
        },
        plate: title.plate.map(hex_of).unwrap_or_default(),
        capitals: title.case == TextCase::Upper,
        shadow: title.shadow,
    };
    let main = title.plate.unwrap_or(title.color);
    let mut colors = vec![hex_of(main), hex_of(title.color)];
    if title.stroke_width > 0.0 {
        colors.push(hex_of(title.stroke_color));
    }
    Kit {
        id,
        name: if name.is_empty() {
            t("kits.untitled")
        } else {
            name
        },
        colors,
        title: lettering.clone(),
        caption: Lettering {
            plate: String::new(),
            ..lettering
        },
        spoken: String::new(),
        shape_fill: hex_of(main),
        shape_outline: String::new(),
        background: String::new(),
    }
}

/// The kits: the program's two, then the user's, by name.
#[derive(Default)]
pub struct KitsPane {
    /// The user's kits' folder: `<config>/kits`.
    dir: PathBuf,
    /// Every kit, as last read.
    pub kits: Vec<Kit>,
    /// Their cards, made once per read so a publish finds them unchanged.
    cards: Vec<KitCardData>,
}

impl KitsPane {
    /// The kits as they are on this machine's disk.
    pub fn open(dirs: &concat_host::AppDirs) -> KitsPane {
        let mut pane = KitsPane {
            dir: dirs.config.join("kits"),
            ..KitsPane::default()
        };
        pane.reread();
        pane
    }

    /// Reads the user's folder again.
    pub fn reread(&mut self) {
        let mut kits = built_in();
        let mut mine = read_kits(&self.dir);
        mine.sort_by_key(|kit| kit.name.to_lowercase());
        kits.extend(mine);
        self.cards = kits.iter().map(card).collect();
        self.kits = kits;
    }

    /// The kit of `id`.
    pub fn get(&self, id: &str) -> Option<&Kit> {
        self.kits.iter().find(|kit| kit.id == id)
    }

    /// The cards, as the Brand page shows them.
    pub fn cards(&self) -> Vec<KitCardData> {
        self.cards.clone()
    }

    /// Writes `kit` into the user's folder, under a name of its own.
    fn save(&self, kit: &mut Kit) -> Result<PathBuf, String> {
        std::fs::create_dir_all(&self.dir)
            .map_err(|error| format!("{}: {error}", self.dir.display()))?;
        let stem = slug(&kit.name);
        let mut path = self.dir.join(format!("{stem}.json"));
        let mut n = 2;
        while path.exists() || built_in().iter().any(|own| own.id == file_stem(&path)) {
            path = self.dir.join(format!("{stem}-{n}.json"));
            n += 1;
        }
        kit.id = file_stem(&path);
        let text = serde_json::to_string_pretty(kit).map_err(|error| error.to_string())?;
        std::fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(path)
    }
}

/// A kit's card: its name, its title font and its colours.
fn card(kit: &Kit) -> KitCardData {
    let colors: Vec<slint::Color> = kit
        .colors
        .iter()
        .map(String::as_str)
        .filter_map(color_of)
        .map(|color| slint::Color::from_rgb_u8(color.r, color.g, color.b))
        .collect();
    KitCardData {
        id: kit.id.as_str().into(),
        name: kit.name.as_str().into(),
        font: kit.title.font.as_str().into(),
        colors: ModelRc::new(VecModel::from(colors)),
    }
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A name as a file's: letters and digits, the rest dashes.
fn slug(name: &str) -> String {
    let out: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let out = out.trim_matches('-').to_owned();
    if out.is_empty() {
        "kit".to_owned()
    } else {
        out
    }
}

/// The kits in `dir`, one JSON file each; a file that does not read is
/// passed over.
fn read_kits(dir: &Path) -> Vec<Kit> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let mut kit: Kit = serde_json::from_str(&text).ok()?;
            kit.id = file_stem(&path);
            if kit.name.trim().is_empty() {
                kit.name = kit.id.clone();
            }
            Some(kit)
        })
        .collect()
}

impl Studio {
    /// Lays the kit of `id` over `scope`, as one edit that one undo takes
    /// back, and says how much it changed.
    pub fn kit_apply(&mut self, id: &str, scope: Scope) {
        let Some(kit) = self.kits.get(id).cloned() else {
            return;
        };
        if self.session.is_none() {
            self.notify(&t("sounds.openProjectFirst"), true);
            return;
        }
        let commands = self.kit_commands(&kit, scope);
        if commands.is_empty() {
            self.notify(&t("kits.nothingToDress"), false);
            return;
        }
        let count = commands.len();
        self.apply(Command::Batch { commands });
        self.notify(&tf("kits.applied", &[&kit.name, &count]), false);
    }

    /// The edits that lay `kit` over `scope`.
    fn kit_commands(&self, kit: &Kit, scope: Scope) -> Vec<Command> {
        let doc = self.committed();
        let sequences: Vec<SequenceId> = match scope {
            Scope::Project => doc.sequences.iter().map(|(id, _)| id).collect(),
            Scope::Video | Scope::Selection => doc_view::showing(doc).into_iter().collect(),
        };
        let picked: Vec<ItemId> = self
            .selection
            .iter()
            .filter_map(|id| doc_view::parse::<ItemId>(id))
            .collect();
        let items: Vec<ItemId> = match scope {
            Scope::Selection => picked,
            Scope::Project | Scope::Video => sequences
                .iter()
                .flat_map(|sequence| doc_view::items_of(doc, *sequence))
                .map(|(id, _)| id)
                .collect(),
        };
        let mut commands = Vec::new();
        let mut caption_lanes: Vec<LaneId> = Vec::new();
        for id in items {
            let Some(item) = doc_view::item(doc, id) else {
                continue;
            };
            let captions = doc_view::lane(doc, item.lane).and_then(|lane| lane.captions.as_ref());
            match &item.content {
                Content::Title(title) => {
                    if let Some(look) = captions {
                        // A caption lane is restyled whole, its look
                        // and every caption on it, as one edit.
                        if !caption_lanes.contains(&item.lane) {
                            caption_lanes.push(item.lane);
                            let dressed = dress(&look.title, &kit.caption, &kit.spoken);
                            commands.push(Command::SetCaptionLook {
                                lane: item.lane,
                                look: Some(CaptionLook {
                                    title: dressed,
                                    offset_y: look.offset_y,
                                }),
                            });
                        }
                    } else {
                        let dressed = dress(title, &kit.title, &kit.spoken);
                        if dressed != *title {
                            commands.push(Command::UpdateClip {
                                item: id,
                                patch: ItemPatch {
                                    title: Some(dressed),
                                    ..ItemPatch::default()
                                },
                            });
                        }
                    }
                }
                Content::Shape(style) => {
                    let mut dressed = style.clone();
                    if let Some(color) = color_of(&kit.shape_fill)
                        && dressed.fill.is_some()
                    {
                        dressed.fill = Some(color);
                    }
                    if let Some(color) = color_of(&kit.shape_outline)
                        && dressed.stroke.is_some()
                    {
                        dressed.stroke = Some(color);
                    }
                    if dressed != *style {
                        commands.push(Command::UpdateClip {
                            item: id,
                            patch: ItemPatch {
                                shape: Some(dressed),
                                ..ItemPatch::default()
                            },
                        });
                    }
                }
                _ => {}
            }
        }
        if scope != Scope::Selection
            && let Some(color) = color_of(&kit.background)
        {
            for sequence in sequences {
                commands.push(Command::SetTimelineBackground {
                    sequence,
                    background: Background::Color(color),
                });
            }
        }
        commands
    }

    /// Writes a kit from the title picked on the timeline: its words name
    /// the kit, its font and colours are the kit's.
    pub fn kit_from_selection(&mut self) {
        let title = self
            .selection
            .iter()
            .filter_map(|id| doc_view::item_by(self.committed(), id))
            .find_map(|item| match &item.content {
                Content::Title(title) => Some(title.clone()),
                _ => None,
            });
        let Some(title) = title else {
            self.notify(&t("kits.pickATitle"), true);
            return;
        };
        let mut kit = from_title(&title, String::new());
        match self.kits.save(&mut kit) {
            Ok(_) => {
                self.kits.reread();
                self.notify(&tf("kits.saved", &[&kit.name]), false);
            }
            Err(error) => self.notify(&error, true),
        }
    }

    /// Shows the user's kits' folder in the file manager, made first when
    /// it is not there yet.
    pub fn kit_open_folder(&mut self) {
        let dir = self.kits.dir.clone();
        let result = std::fs::create_dir_all(&dir)
            .map_err(|error| error.to_string())
            .and_then(|()| crate::platform::open_link(&dir.to_string_lossy()));
        if let Err(error) = result {
            self.notify(&error, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A colour is read from `#RRGGBB` and nothing else.
    #[test]
    fn colours_read_from_hex() {
        assert_eq!(color_of("#F5926C"), Some(Color::rgb(0xF5, 0x92, 0x6C)));
        assert_eq!(color_of("f5926c"), None);
        assert_eq!(color_of(""), None);
        assert_eq!(hex_of(Color::rgb(1, 2, 255)), "#0102FF");
    }

    /// A kit's name becomes a file's name.
    #[test]
    fn a_name_is_a_file_name() {
        assert_eq!(slug("Minha Marca!"), "minha-marca");
        assert_eq!(slug("---"), "kit");
    }

    /// The program's kits are the videomaker's.
    #[test]
    fn the_built_in_kits_are_two() {
        let kits = built_in();
        assert_eq!(kits.len(), 2);
        assert!(kits.iter().all(|kit| kit.colors.len() == 5));
        assert!(
            kits.iter()
                .all(|kit| kit.colors.iter().all(|hex| color_of(hex).is_some()))
        );
    }
}
