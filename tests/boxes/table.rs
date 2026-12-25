//! A folder of saves, and a family of games made for these tests.

use std::fs;
use std::path::PathBuf;

use hearth_boxes::family::{
    Alphabet, Answer, Book, BookBox, BookSlot, Bytes, Checkup, Creature, Departure, Description,
    Error, Evolution, Family, Move, NameRefusal, Refusal, Request, Return, Trait, Verdict,
};
use hearth_boxes::session::{self, COLLECTION, Session};
use hearth_boxes::vault::Vault;
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

/// A creature is `name:experience`, and can go on with `:type:origin`. The names in capitals only
/// exist from generation 4 on, and those that start with `star` are shiny.
/// No real game could have made those that start with `odd`, nor a game of generation 4 `cop`, and
/// nothing tells for those that start with `gift`. A trade makes of `larva` a `moth`, and uses what
/// it holds. The only move of a creature is itself.
/// It goes on with `:gene`, from 0 to 9, which the player can change, unlike its colour. A move that
/// it is taught becomes its gene, by its number. The gene is a part of what tells it from the others.
/// It ends with `:nickname`, which can't have a `#`, and which those that start with `gift` keep.
pub fn creature(generation: u8, text: &str) -> Creature {
    Creature {
        generation,
        bytes: Bytes(text.as_bytes().to_vec()),
    }
}

pub fn text(creature: &Creature) -> String {
    String::from_utf8_lossy(&creature.bytes.0).into_owned()
}

pub fn name(creature: &Creature) -> String {
    text(creature)
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned()
}

pub fn experience(creature: &Creature) -> u32 {
    text(creature)
        .split(':')
        .nth(1)
        .and_then(|number| number.parse().ok())
        .unwrap_or_default()
}

pub fn gene(creature: &Creature) -> i32 {
    let text = text(creature);
    let gene = text.split(':').nth(4);
    gene.and_then(|gene| gene.parse().ok()).unwrap_or_default()
}

fn with_name(one: &Creature, name: &str) -> Creature {
    let text = text(one);
    let mut parts: Vec<_> = text.split(':').collect();
    parts.resize(5, "");
    parts.push(name);
    creature(one.generation, parts.join(":").trim_end_matches(':'))
}

fn with_gene(one: &Creature, gene: i32) -> Creature {
    let text = text(one);
    let mut parts: Vec<_> = text.split(':').collect();
    parts.resize(5.max(parts.len()), "");
    let gene = gene.to_string();
    parts[4] = &gene;
    creature(one.generation, &parts.join(":"))
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Save {
    pub playthrough: String,
    pub generation: u8,
    pub intact: bool,
    /// `?` is not readable.
    pub boxes: Vec<Vec<Option<String>>>,
}

/// The program of the family does not survive this file.
pub const BREAKS: &[u8] = b"breaks";

/// `nick` has a name that games do not take. `item` puts an object down when it comes back, and
/// `learner` learns a move when it lives something.
pub struct TestFamily;

impl Family for TestFamily {
    fn ask(&mut self, request: &Request<'_>) -> std::result::Result<Answer, Error> {
        let unreadable = |error: serde_json::Error| Error::Failed(error.to_string());
        let mut answer = Answer::default();
        match request {
            Request::Open { save, .. } if save.0 == BREAKS => {
                return Err(Error::Unexpected("nothing".to_owned()));
            }
            Request::Open { save, .. } => {
                let save: Save = serde_json::from_slice(&save.0).map_err(unreadable)?;
                let slot = |held: &String| match held.as_str() {
                    "?" => BookSlot::default(),
                    held => {
                        let creature = creature(save.generation, held);
                        BookSlot {
                            description: Some(description(&creature)),
                            creature: Some(creature),
                        }
                    }
                };
                let boxes = save.boxes.iter().map(|slots| BookBox {
                    name: String::new(),
                    slots: slots.iter().map(|held| held.as_ref().map(slot)).collect(),
                });
                answer.book = Some(Book {
                    game: save.playthrough.clone(),
                    generation: save.generation,
                    playthrough: save.playthrough.clone(),
                    alphabet: Alphabet::Western,
                    intact: save.intact,
                    trainer: String::new(),
                    played_minutes: 0,
                    seen: 0,
                    box_size: 4,
                    boxes: boxes.collect(),
                });
            }
            Request::Describe { creature, .. } => answer.description = Some(description(creature)),
            Request::Depart {
                original,
                game,
                last,
                ..
            } => {
                let generation = if ["old", "other"].contains(game) {
                    2
                } else if *game == "third" {
                    3
                } else {
                    4
                };
                if generation < 4 && name(original).chars().all(char::is_uppercase) {
                    answer.refusal = Some(Refusal::Unknown);
                } else {
                    // The game finds the creature as it left it, unless it lived something since.
                    let bytes = match last {
                        Some(last) if last.original == *original => last.copy.bytes.clone(),
                        _ => original.bytes.clone(),
                    };
                    answer.departure = Some(Departure {
                        copy: Creature { generation, bytes },
                        lost_moves: Vec::new(),
                        item_stays: false,
                        ability_changes: false,
                        nickname_stays: name(original) == "nick",
                        trainer_changes: false,
                    });
                }
            }
            Request::Carry {
                original,
                left,
                back,
                ..
            } => {
                let changed = left.bytes != back.bytes;
                answer.back = Some(Return {
                    creature: Creature {
                        generation: original.generation,
                        bytes: if changed && gene(back) != gene(original) {
                            with_gene(back, gene(original)).bytes
                        } else if changed {
                            back.bytes.clone()
                        } else {
                            original.bytes.clone()
                        },
                    },
                    learned_moves: if changed && name(original) == "learner" {
                        vec![1]
                    } else {
                        Vec::new()
                    },
                    item_stays: false,
                    left_item: (name(original) == "item").then_some(1),
                    earlier: experience(back) < experience(left)
                        || (changed && experience(back) < experience(original)),
                });
            }
            Request::Write { save, boxes } => {
                let mut save: Save = serde_json::from_slice(&save.0).map_err(unreadable)?;
                for one in boxes {
                    save.boxes[one.index] = one
                        .slots
                        .iter()
                        .map(|slot| slot.as_ref().map(text))
                        .collect();
                }
                answer.save = Some(Bytes(serde_json::to_vec(&save).map_err(unreadable)?));
            }
            Request::Evolve { creature: one } => {
                let text = text(one);
                answer.evolved = text
                    .starts_with("larva")
                    .then(|| creature(one.generation, &text.replace("larva", "moth")));
            }
            Request::Rename {
                creature: one,
                name: new,
                ..
            } => {
                if new.contains('#') {
                    answer.name_refusal = Some(NameRefusal::Characters);
                } else if name(one).starts_with("gift") {
                    answer.name_refusal = Some(NameRefusal::Fixed);
                } else {
                    let new = if *new == name(one) { "" } else { *new };
                    answer.renamed = Some(with_name(one, new));
                }
            }
            Request::Edit {
                creature: one,
                changed,
                by,
            } => {
                answer.edited = match changed {
                    Trait::Gene(_) => Some(with_gene(one, (gene(one) + by).clamp(0, 9))),
                    Trait::Shiny | Trait::Nature | Trait::Ability => None,
                };
            }
            Request::Restore { creature, former } => {
                answer.edited = Some(with_gene(creature, gene(former)));
            }
            Request::Teach {
                creature, number, ..
            } => answer.edited = Some(with_gene(creature, i32::from(*number))),
            Request::Moves { .. } => {
                let named = |(number, name): (u16, &str)| Move {
                    number,
                    name: name.to_owned(),
                    kind: "normal".to_owned(),
                };
                let moves = [
                    (3, "Tackle"),
                    (5, "Échange"),
                    (1, "Acid"),
                    (4, "Tail"),
                    (2, "Ember"),
                ];
                answer.moves = Some(moves.map(named).into());
            }
            Request::Pictures { .. } => return Err(Error::Failed("there is none".to_owned())),
        }
        Ok(answer)
    }
}

fn description(creature: &Creature) -> Description {
    let text = text(creature);
    let more = |place| {
        let part = text.split(':').nth(place);
        part.filter(|part| !part.is_empty()).map(str::to_owned)
    };
    Description {
        identity: format!(
            "{}{}",
            name(creature).replace("moth", "larva"),
            gene(creature)
        ),
        number: 0,
        form: 0,
        species: name(creature),
        nickname: more(5),
        level: experience(creature),
        types: more(2).into_iter().collect(),
        gender: None,
        nature: None,
        ability: None,
        item: None,
        shiny: name(creature).starts_with("star"),
        egg: name(creature).starts_with("egg"),
        origin: more(3),
        met: None,
        trainer: String::new(),
        moves: vec![text.clone()],
        move_types: vec!["normal".to_owned()],
        stats: Vec::new(),
        genes: vec![0, gene(creature).unsigned_abs()],
        max_gene: 9,
        max_name: 10,
        training: Vec::new(),
        checkup: Checkup {
            verdict: if name(creature).starts_with("odd")
                || (name(creature) == "cop" && creature.generation == 4)
            {
                Verdict::Impossible
            } else if name(creature).starts_with("gift") {
                Verdict::Unsure
            } else {
                Verdict::Possible
            },
            wrong: Vec::new(),
        },
        evolution: text.starts_with("larva").then(|| Evolution {
            species: text.replace("larva", "moth"),
            number: 0,
            form: 0,
            item: Some("silk".to_owned()),
        }),
    }
}

/// The bytes of a save.
pub fn save(playthrough: &str, generation: u8, boxes: &[[&str; 4]]) -> serde_json::Result<Vec<u8>> {
    let slot = |held: &&str| (!held.is_empty()).then(|| (*held).to_owned());
    serde_json::to_vec(&Save {
        playthrough: playthrough.to_owned(),
        generation,
        intact: true,
        boxes: boxes
            .iter()
            .map(|slots| slots.iter().map(slot).collect())
            .collect(),
    })
}

/// The creatures of a save, by box.
pub fn held_in(save: &[u8]) -> std::io::Result<Vec<Vec<String>>> {
    let save: Save = serde_json::from_slice(save)?;
    let slot = |held: Option<String>| held.unwrap_or_default();
    Ok(save
        .boxes
        .into_iter()
        .map(|slots| slots.into_iter().map(slot).collect())
        .collect())
}

pub struct Table {
    directory: TempDir,
}

impl Table {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            directory: TempDir::new()?,
        })
    }

    pub fn folder(&self) -> PathBuf {
        self.directory.path().to_owned()
    }

    pub fn state(&self) -> PathBuf {
        self.directory.path().join(".state")
    }

    pub fn path(&self, playthrough: &str) -> PathBuf {
        self.directory.path().join(format!("{playthrough}.sav"))
    }

    pub fn put(
        &self,
        playthrough: &str,
        generation: u8,
        boxes: &[[&str; 4]],
    ) -> std::io::Result<PathBuf> {
        let path = self.path(playthrough);
        fs::write(&path, save(playthrough, generation, boxes)?)?;
        Ok(path)
    }

    pub fn held(&self, playthrough: &str) -> std::io::Result<Vec<Vec<String>>> {
        held_in(&fs::read(self.path(playthrough))?)
    }

    pub fn session(&self) -> std::result::Result<Session<TestFamily>, session::Error> {
        Session::open(TestFamily, Vault::open(self.state(), COLLECTION)?, "en")
    }
}
