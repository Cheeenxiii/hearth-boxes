//! What the screens draw, described to QML from the state of the desk.

use std::iter;
use std::path::Path;
use std::time::UNIX_EPOCH;

use cxx_qt_lib::QUrl;

use crate::bridge::described::Described;
use crate::desk::{
    Act, AllFocus, Cell, Choice, Desk, Hand, Line, Note, Over, Row, SEARCH_COLUMNS, SORTED_BOXES,
    Side, SortLine, Sorter, Subject, lines,
};
use crate::family::{Description, NameRefusal, Point, Refusal};
use crate::gallery::Gallery;
use crate::keeper::{Answer, Failure, Found, Question};
use crate::saves::Outcome;
use crate::session::{Blocked, BoxPlace, Place, TwinAt};
use crate::shelf;
use crate::shown::{Destination, Passage, ShownBox, ShownGame, ShownSlot, Trip, Truth};
use crate::sorting::{By, Sorting};

/// How many creatures are described on each side of the one that has the focus, among those that
/// are found: more than the page can show, and there can be hundreds. The same for the moves.
const AROUND: usize = 64;

/// How many of the places that know a creature its sheet has room for.
const VISITS: usize = 3;

pub struct View<'a> {
    pub desk: &'a Desk,
    pub gallery: &'a Gallery,
}

impl View<'_> {
    /// `folder`, the names of those `inside`, and the `focus`, 0 for the folder itself.
    pub fn folders(&self) -> Described {
        let folders = self.desk.folders();
        let names: Vec<_> = folders.inside.iter().map(|it| shelf::name_of(it)).collect();
        Described::default()
            .text("folder", &folders.folder.to_string_lossy())
            .texts("inside", &names)
            .number("focus", folders.focus)
    }

    /// The saves as `found`, the `focus`, whether they were looked for, `isRead`, the `folder` where
    /// they are, or whether the console lends them, `lent`, and how many creatures the player has,
    /// `count`, and changes that are not saved, `changes`.
    pub fn games(&self) -> Described {
        let games = self.desk.games();
        let shown = self.desk.shown();
        let folder = self
            .desk
            .kept()
            .folder
            .as_ref()
            .map(|it| shelf::name_of(it));
        let has_files = self.desk.has_a_folder();
        Described::default()
            .list("found", games.found.iter().map(|one| found(one, has_files)))
            .with("lent", &!has_files)
            .number("focus", games.focus)
            .with("isRead", &games.is_read)
            .text("folder", &folder.unwrap_or_default())
            .number("count", shown.count)
            .number("changes", shown.changes)
    }

    /// The box that a side shows: its `name`, `index`, how many `boxes` there are, the `game`, if
    /// any, and its `slots`.
    pub fn side(&self, side: Side) -> Described {
        let (boxes, shown) = (self.desk.boxes(), self.desk.shown());
        let within = boxes.within(side);
        let Some(one) = shown.box_at(within) else {
            return Described::default().list("slots", []).number("boxes", 0);
        };
        let places = (0..one.slots.len()).map(|slot| Place { within, slot });
        self.named(within)
            .number("boxes", shown.siblings(within).len())
            .list("slots", places.map(|place| self.slot(place)))
    }

    /// The `name`, the `index` and the `game` of a box.
    fn named(&self, within: BoxPlace) -> Described {
        let shown = self.desk.shown();
        let (index, game) = match within {
            BoxPlace::Home(index) => (index, None),
            BoxPlace::Game(game, index) => (index, shown.games.get(game)),
        };
        let one = shown.box_at(within);
        Described::default()
            .text("name", one.map_or("", |one| &one.name))
            .number("index", index)
            .number("held", one.map_or(0, ShownBox::count))
            .number("size", one.map_or(0, |one| one.slots.len()))
            .text_if("game", game.map(|game| game.game.as_str()))
            .with("damaged", &game.is_some_and(|game| game.is_damaged))
    }

    /// Whether it is `held` or `unreadable`, and what [`Self::creature`] tells. One that is carried
    /// is `away`.
    fn slot(&self, place: Place) -> Described {
        match self.desk.shown().slot(place) {
            None | Some(ShownSlot::Empty) => Described::default(),
            Some(ShownSlot::Unreadable) => Described::default().with("unreadable", &true),
            Some(ShownSlot::Held(creature)) => self
                .creature(&creature.description)
                .with("held", &true)
                .with("twin", &creature.twin.is_some())
                .with("away", &self.desk.boxes().carries(place)),
        }
    }

    /// The `name`, the `level` and the `picture`, if there is one.
    fn creature(&self, one: &Description) -> Described {
        let picture = if one.egg {
            None
        } else {
            self.gallery.picture(one.number, one.form, one.shiny)
        };
        Described::default()
            .text("name", one.name())
            .with("level", &one.level)
            .with("egg", &one.egg)
            .with("shiny", &one.shiny)
            .text_if("picture", picture.map(|it| address(&it)).as_deref())
    }

    /// Where the cursor is and what it does: the `side`, whether the `banner` has the focus, the
    /// `frame`, whether it is `framing`, what the button that
    /// accepts does, `act`, whether the box is too short for what is carried, `cramped`, what is
    /// `carried`, and what the strip tells: `about` a creature, a `note`, or the boxes `before` and
    /// `after`.
    pub fn boxes(&self) -> Described {
        let (boxes, shown) = (self.desk.boxes(), self.desk.shown());
        let (corner, size) = boxes.frame();
        let frame = cell(corner)
            .number("rows", size.rows)
            .number("columns", size.columns);
        let mut described = Described::default()
            .with("atGame", &(boxes.side() == Side::Game))
            .with("banner", &boxes.banner())
            .with("framing", &matches!(boxes.hand(), Hand::Framing(_)))
            .object("frame", frame)
            .with("cramped", &!boxes.has_room(shown))
            .text_if("act", boxes.act(shown).map(act))
            .number("changes", shown.changes)
            .number("count", shown.count);
        if let Hand::Carrying(carried) = boxes.hand() {
            let creatures = carried.each().filter_map(|(place, at)| {
                let creature = &shown.held(place)?.description;
                let refusal = boxes.refusal(place).map(reason);
                let creature = self.creature(creature).object("at", cell(at));
                Some(creature.text_if("refusal", refusal))
            });
            described = described
                .list("carried", creatures)
                .object("from", self.named(carried.from));
        } else if let Some(creature) = shown.held(boxes.place()) {
            let about = self
                .about(&creature.description)
                .with("twin", &creature.twin.is_some());
            described = described.object(
                "about",
                match boxes.passage(boxes.place()) {
                    Some(passage) => about.object("passage", tell(passage)),
                    None => about,
                },
            );
        } else if matches!(shown.slot(boxes.place()), Some(ShownSlot::Unreadable)) {
            described = described.with("unreadable", &true);
        }
        if let Some(note) = boxes.note() {
            let note = match note {
                Note::Stayed(names, blocked) => Described::default()
                    .texts("names", names)
                    .text("reason", reason(*blocked)),
                Note::Sorted => Described::default().with("sorted", &true),
            };
            described = described.object("note", note);
        }
        let within = boxes.within(boxes.side());
        let count = shown.siblings(within).len();
        if count > 1 {
            let beside = |after| self.named(within.sibling((within.index() + after) % count));
            described = described
                .object("before", beside(count - 1))
                .object("after", beside(1));
        }
        described
    }

    /// What [`Self::creature`] tells, and all that the player reads about it.
    fn about(&self, one: &Description) -> Described {
        let mut stats = cxx_qt_lib::QList::<i32>::default();
        for stat in &one.stats {
            stats.append(i32::try_from(*stat).unwrap_or(i32::MAX));
        }
        self.creature(one)
            .text("species", &one.species)
            .texts("types", &one.types)
            .texts("moves", &one.moves)
            .with("stats", &stats)
            .text_if("nature", one.nature.as_deref())
            .text_if("ability", one.ability.as_deref())
    }

    /// The `trips`, and that and the `button` that have the focus.
    pub fn review(&self) -> Described {
        let (review, shown) = (self.desk.review(), self.desk.shown());
        let button = review.button.and_then(|button| i32::try_from(button).ok());
        Described::default()
            .list("trips", shown.trips.iter().map(|trip| self.trip(trip)))
            .number("trip", review.trip)
            .with("button", &button.unwrap_or(-1))
    }

    /// Those that arrived, as `trips`, and the names of the saves that wait to be back, as
    /// `waiting`.
    pub fn done(&self) -> Described {
        let done = self.desk.done();
        let waiting: Vec<_> = done.waiting.iter().map(|it| shelf::name_of(it)).collect();
        Described::default()
            .list("trips", done.trips.iter().map(|trip| self.trip(trip)))
            .texts("waiting", &waiting)
    }

    fn trip(&self, trip: &Trip) -> Described {
        let name = |game: usize| Some(self.desk.shown().games.get(game)?.game.as_str());
        let change = match trip.to {
            Destination::Evolved => Some("evolved"),
            Destination::Renamed => Some("renamed"),
            Destination::Edited => Some("edited"),
            Destination::Restored => Some("restored"),
            Destination::Released => Some("released"),
            Destination::Home | Destination::Game(_) | Destination::Settled { .. } => None,
        };
        let (game, left, replaced) = match trip.to {
            Destination::Evolved
            | Destination::Renamed
            | Destination::Edited
            | Destination::Restored
            | Destination::Released
            | Destination::Home => (None, None, false),
            Destination::Game(game) => (name(game), None, false),
            Destination::Settled { game, replaced } => (None, name(game), replaced),
        };
        let former = trip.former.as_ref().map(|it| match trip.to {
            Destination::Renamed => it.name(),
            _ => it.species.as_str(),
        });
        let used = trip.former.as_ref().and_then(|it| it.evolution.as_ref());
        self.creature(&trip.description)
            .text_if("game", game)
            .text_if("left", left)
            .text_if("change", change)
            .with("replaced", &replaced)
            .texts("moves", &trip.moves)
            .texts("waitingMoves", &trip.waiting_moves)
            .text_if("waitingItem", trip.waiting_item.as_deref())
            .with("abilityChanges", &trip.ability_changes)
            .with("nameStays", &trip.name_stays)
            .with("trainerChanges", &trip.trainer_changes)
            .with("putsItemDown", &trip.puts_item_down)
            .number("learnedMoves", trip.learned_moves)
            .with("recalled", &trip.is_recalled)
            .text("species", &trip.description.species)
            .text_if("former", former)
            .text_if("usedItem", used.and_then(|it| it.item.as_deref()))
    }

    /// The creature of the game, the `question` about it, the `answers` and the `focus`.
    pub fn asking(&self) -> Described {
        let Some(asking) = self.desk.asking() else {
            return Described::default().texts("answers", []);
        };
        let answers = self.desk.answers();
        let answers: Vec<_> = answers
            .iter()
            .map(|answer| {
                let name = match answer {
                    Some(Answer::KeepMine) => "mine",
                    Some(Answer::KeepTheirs) => "theirs",
                    Some(Answer::Same) => "same",
                    Some(Answer::Another) => "another",
                    None => "later",
                };
                name.to_owned()
            })
            .collect();
        self.about(&asking.creature)
            .text("game", &asking.game)
            .text("question", question(asking.question))
            .texts("answers", &answers)
            .number("focus", asking.focus)
    }

    /// Every box of a side, as `boxes`, the `focus`, whether the way to the search has it instead,
    /// `searching`, and the `slots` of that one.
    pub fn all(&self) -> Described {
        let AllFocus { index, at_search } = self.desk.all();
        let boxes = self.desk.boxes();
        let within = boxes.within(boxes.side()).sibling(index);
        let count = self.desk.shown().siblings(within).len();
        let slots = self.desk.shown().box_at(within);
        let slots = slots.map_or(0, |one| one.slots.len());
        Described::default()
            .list(
                "boxes",
                (0..count).map(|index| self.named(within.sibling(index))),
            )
            .with("searching", &at_search)
            .number("focus", index)
            .list(
                "slots",
                (0..slots).map(|slot| self.slot(Place { within, slot })),
            )
    }

    /// How many creatures are found, `count`, among the `total`, in how many `columns`, and the `focus`; those `around` it,
    /// from the one of number `first`, as [`Self::slot`] does; what is told `about` the one with the
    /// focus, and the box where it is, `within`. The `rows` are what can be changed, with a `name`
    /// and a `value`, empty when it keeps everything, and the `part` that it starts, if any; the one of number `row` has the focus instead
    /// if it is not -1. While what can go to the `game` is looked for, it is `trying`.
    pub fn search(&self) -> Described {
        let (search, shown) = (self.desk.search(), self.desk.shown());
        let boxes = self.desk.boxes();
        let first = search.focus.saturating_sub(AROUND);
        let around = search.found.iter().skip(first).take(2 * AROUND);
        let row = search.row.and_then(|row| i32::try_from(row).ok());
        let game = boxes.game().and_then(|game| shown.games.get(game));
        let game = game.map_or("", |game| &game.game);
        let rows = Row::ALL.map(|row| {
            let (name, value) = match row {
                Row::By => ("by", by(search.sorting.by)),
                Row::Order => ("order", order(search.sorting)),
                Row::Passage => ("passage", if search.can_go { game } else { "" }),
                Row::Origin => ("origin", search.origin.unwrap_or_default()),
                Row::Type => ("type", search.kind.unwrap_or_default()),
                Row::Check => (
                    "check",
                    match search.sound {
                        None => "",
                        Some(true) => "possible",
                        Some(false) => "other",
                    },
                ),
                Row::Shiny => ("shiny", if search.shiny { "only" } else { "" }),
            };
            let part = match row {
                Row::By => Some("sort"),
                Row::Passage => Some("filter"),
                _ => None,
            };
            let row = Described::default().text("name", name);
            row.text("value", value).text_if("part", part)
        });
        let described = Described::default()
            .number("count", search.found.len())
            .number("total", search.total)
            .number("columns", SEARCH_COLUMNS)
            .number("focus", search.focus)
            .number("first", first)
            .list("around", around.map(|place| self.slot(*place)))
            .list("rows", rows)
            .with("row", &row.unwrap_or(-1))
            .with("trying", &self.desk.is_trying());
        let Some(place) = search.found.get(search.focus) else {
            return described;
        };
        match shown.held(*place) {
            Some(creature) => described
                .object("about", self.about(&creature.description))
                .object("within", self.named(place.within)),
            None => described,
        }
    }

    /// What [`Self::about`] tells about a creature and all the rest: what the check says, `truth`,
    /// and its `points`, each one `wrong` or not; the moves that it has `elsewhere`, by `game`, or
    /// in the boxes of the player without one, and how many `more` places there are; and its
    /// `index` among the `total` that the player goes through.
    pub fn sheet(&self) -> Described {
        let sheet = self.desk.sheet();
        let creature = sheet.and_then(|sheet| self.desk.shown().held(sheet.place()));
        let (Some(sheet), Some(creature)) = (sheet, creature) else {
            return Described::default()
                .list("points", [])
                .list("elsewhere", []);
        };
        let one = &creature.description;
        // The first two generations have neither abilities nor most of the belongings.
        let has_all = one.ability.is_some();
        let points = [
            (Point::Encounter, "encounter", true),
            (Point::Level, "level", true),
            (Point::Moves, "moves", true),
            (Point::Ability, "ability", has_all),
            (Point::Genes, "genes", true),
            (Point::Training, "training", true),
            (Point::Trainer, "trainer", true),
            (Point::Belongings, "belongings", has_all),
        ];
        let points = points.into_iter().filter_map(|(point, name, is_there)| {
            let is_wrong = one.checkup.wrong.contains(&point);
            let line = Described::default().text("name", name);
            (is_there || is_wrong).then(|| line.with("wrong", &is_wrong))
        });
        let elsewhere = sheet.elsewhere.iter().take(VISITS).map(|one| {
            Described::default()
                .text_if("game", one.game.as_deref())
                .texts("moves", &one.moves)
        });
        let described = self
            .about(one)
            .number("number", one.number as usize)
            .texts("moveTypes", &one.move_types)
            .text("trainer", &one.trainer)
            .text_if("gender", one.gender.as_deref())
            .text_if("item", one.item.as_deref())
            .text_if("origin", one.origin.as_deref())
            .text("truth", truth(creature.truth()))
            .with("edited", &creature.is_edited)
            .list("points", points)
            .list("elsewhere", elsewhere)
            .number("more", sheet.elsewhere.len().saturating_sub(VISITS))
            .number("index", sheet.index)
            .number("total", sheet.places.len());
        match &one.met {
            Some(met) => described
                .text("metPlace", &met.place)
                .with("metLevel", &met.level),
            None => described,
        }
    }

    /// The `creatures` that the `game` was lent and that are not in its boxes, the `focus`, and whether
    /// some of its slots are `unreadable`.
    pub fn absent(&self) -> Described {
        let (boxes, shown) = (self.desk.boxes(), self.desk.shown());
        let game = boxes.game().and_then(|game| shown.games.get(game));
        let creatures = self.desk.absent().iter();
        Described::default()
            .list(
                "creatures",
                creatures.map(|one| self.about(&one.description)),
            )
            .text("game", game.map_or("", |game| &game.game))
            .number("focus", self.desk.absent_focus())
            .with("unreadable", &game.is_some_and(ShownGame::has_unreadable))
    }

    /// What a trade would make of the creature that has the focus: what it is `now`, what it would be
    /// `then`, and the `item` that this uses.
    pub fn evolution(&self) -> Described {
        let Some((one, evolution)) = self.desk.evolution() else {
            return Described::default();
        };
        let then = Description {
            number: evolution.number,
            form: evolution.form,
            ..one.clone()
        };
        Described::default()
            .object("now", self.creature(one).text("species", &one.species))
            .object(
                "then",
                self.creature(&then).text("species", &evolution.species),
            )
            .text_if("item", evolution.item.as_deref())
    }

    /// The creature that has the focus, with the `item` that it holds, whether it is the `copy` of one
    /// of the player, and its `waitingItem` there.
    pub fn leaver(&self) -> Described {
        let Some(one) = self.desk.changeable() else {
            return Described::default();
        };
        self.creature(&one.description)
            .text_if("item", one.description.item.as_deref())
            .with("copy", &one.original.is_some())
            .text_if("waitingItem", one.waiting_item.as_deref())
    }

    /// Either the `species` of the creature that is named or the index of the `box`, and why the last
    /// name is refused, `refusal`.
    pub fn naming(&self) -> Described {
        let Some(naming) = self.desk.naming() else {
            return Described::default();
        };
        let shown = self.desk.shown();
        let described = Described::default().text_if(
            "refusal",
            naming.refusal.map(|refusal| match refusal {
                NameRefusal::Characters => "characters",
                NameRefusal::Fixed => "fixed",
            }),
        );
        match naming.subject {
            Subject::Creature(place) => {
                let species = shown
                    .held(place)
                    .map(|one| one.description.species.as_str());
                described.text_if("species", species)
            }
            Subject::Box(index) => described.number("box", index),
        }
    }

    /// The `rows` of what can be chosen, with a `name` and a `value`, and the `line` that has the
    /// focus, after them for the button; how many creatures there are, `count`, and how many are
    /// `moving`; whether the page shows what is there `now`; and what it shows: the box `within`
    /// with its `slots`, or some `boxes` among the `total`, with how many creatures each has, the
    /// `first` ones and whether it stays as it is, `kept`; and how many of all are `kept`, and
    /// `unreadable`.
    pub fn sorter(&self) -> Described {
        let Some(sorter) = self.desk.sorter() else {
            return ["rows", "slots", "boxes"]
                .into_iter()
                .fold(Described::default(), |described, name| {
                    described.list(name, [])
                });
        };
        let shown = self.desk.shown();
        let rows = sorter.lines(shown).into_iter().filter_map(|line| {
            let (name, value) = match line {
                SortLine::What => ("what", if sorter.all { "all" } else { "box" }),
                SortLine::By => ("by", by(sorter.sorting.by)),
                SortLine::Order => ("order", order(sorter.sorting)),
                SortLine::Named if sorter.named_too => ("named", "sorted"),
                SortLine::Named => ("named", "kept"),
                SortLine::Go => return None,
            };
            Some(Described::default().text("name", name).text("value", value))
        });
        let described = Described::default()
            .list("rows", rows)
            .number("line", sorter.line)
            .number("count", sorter.order.len())
            .number("moving", sorter.moving)
            .with("now", &sorter.shows_now)
            .object("within", self.named(sorter.within));
        let siblings = shown.siblings(sorter.within);
        let total = siblings.len();
        let unreadable = siblings.iter().filter(|one| one.has_unreadable()).count();
        if sorter.all {
            let boxes = (sorter.first..total).take(SORTED_BOXES);
            let boxes = boxes.map(|index| self.sorted_box(sorter, sorter.within.sibling(index)));
            described
                .number("total", total)
                .number("unreadable", unreadable)
                .number("kept", total - sorter.boxes.len())
                .list("slots", [])
                .list("boxes", boxes)
        } else {
            let size = self.desk.shown().box_at(sorter.within);
            let size = size.map_or(0, |one| one.slots.len());
            let held = self.sorted(sorter, sorter.within);
            let slots = (0..size).map(|slot| match held.get(slot) {
                Some(Some(place)) => self.slot(*place),
                _ => Described::default(),
            });
            described.list("slots", slots).list("boxes", [])
        }
    }

    /// Where the creatures are that a box has, slot after slot, now or once it is sorted.
    fn sorted(&self, sorter: &Sorter, within: BoxPlace) -> Vec<Option<Place>> {
        if !sorter.shows_now && sorter.boxes.contains(&within) {
            let after = sorter.after(within, self.desk.shown());
            return after.iter().copied().map(Some).collect();
        }
        let shown = self.desk.shown();
        let size = shown.box_at(within).map_or(0, |one| one.slots.len());
        let places = (0..size).map(|slot| Place { within, slot });
        places
            .map(|place| shown.held(place).map(|_| place))
            .collect()
    }

    fn sorted_box(&self, sorter: &Sorter, within: BoxPlace) -> Described {
        let held: Vec<_> = self.sorted(sorter, within).into_iter().flatten().collect();
        self.named(within)
            .number("held", held.len())
            .with("kept", &!sorter.boxes.contains(&within))
            .list("first", held.iter().take(3).map(|place| self.slot(*place)))
    }

    /// The creature that the player changes, with what the check says, `truth`, and whether it is
    /// `edited`; the `lines`, with a `name` and a `value`, or an `amount` out of `most`, and the one
    /// that has the focus, `line`.
    pub fn editor(&self) -> Described {
        let shown = self.desk.shown();
        let editor = self.desk.editor();
        let Some((editor, creature)) = editor.and_then(|it| Some((it, shown.held(it.place)?)))
        else {
            return Described::default().list("lines", []);
        };
        let one = &creature.description;
        let lines = lines(one, creature.is_edited).into_iter().map(|line| {
            let described = Described::default();
            match line {
                Line::Shiny => described.text("name", "shiny").with("on", &one.shiny),
                Line::Nature => described
                    .text("name", "nature")
                    .text_if("value", one.nature.as_deref()),
                Line::Ability => described
                    .text("name", "ability")
                    .text_if("value", one.ability.as_deref()),
                Line::Moves => described
                    .text("name", "moves")
                    .text("value", &one.moves.join(", ")),
                Line::Gene(gene) => described
                    .text("name", "gene")
                    .number("gene", gene)
                    .with("amount", &one.genes[gene])
                    .with("most", &one.max_gene),
                Line::Restore => described.text("name", "restore"),
            }
        });
        self.creature(one)
            .text("truth", truth(creature.truth()))
            .with("edited", &creature.is_edited)
            // The first two generations have a single value for both.
            .with("oneSpecial", &one.nature.is_none())
            .list("lines", lines)
            .number("line", editor.row)
    }

    /// The `slots` of the moves of that creature, with a `name` and a `type`, the one that has the
    /// focus, `slot`, and whether the list has it instead, `choosing`; how many moves there are to
    /// choose, `count`, those `around` the `focus` and the number of the `first` of them. The one of
    /// number 0 has no name: it stands for none.
    pub fn moves(&self) -> Described {
        let editor = self.desk.editor();
        let shown = self.desk.shown();
        let Some((editor, creature)) = editor.and_then(|it| Some((it, shown.held(it.place)?)))
        else {
            return Described::default().list("slots", []).list("around", []);
        };
        let one = &creature.description;
        let named =
            |name: &str, kind: &str| Described::default().text("name", name).text("type", kind);
        let known = one.moves.iter().zip(&one.move_types);
        let slots = known.map(|(name, kind)| named(name, kind));
        let slots = slots.chain((one.moves.len()..4).map(|_| Described::default()));
        let focus = editor.choice.unwrap_or_default();
        let first = focus.saturating_sub(AROUND);
        let all = iter::once(Described::default());
        let all = all.chain(editor.moves.iter().map(|it| named(&it.name, &it.kind)));
        Described::default()
            .list("slots", slots)
            .number("slot", editor.slot)
            .with("choosing", &editor.choice.is_some())
            .number("count", editor.moves.len() + 1)
            .number("focus", focus)
            .number("first", first)
            .list("around", all.skip(first).take(2 * AROUND))
    }

    /// The names of the options.
    pub fn choices(&self) -> Vec<&'static str> {
        let choices = self.desk.choices().into_iter();
        choices
            .map(|choice| match choice {
                Choice::Sheet => "sheet",
                Choice::TakeSeveral => "several",
                Choice::Rename => "rename",
                Choice::NameBox => "name-box",
                Choice::Sort => "sort",
                Choice::Evolve => "evolve",
                Choice::Edit => "edit",
                Choice::Duplicate => "duplicate",
                Choice::Release => "release",
                Choice::Undo => "undo",
                Choice::Find => "find",
                Choice::ChangeFolder => "folder",
                Choice::Settings => "settings",
            })
            .collect()
    }
}

fn cell(cell: Cell) -> Described {
    Described::default()
        .number("row", cell.row)
        .number("column", cell.column)
}

/// The address of a file, as the view reads it.
fn address(file: &Path) -> String {
    let file = file.to_string_lossy();
    QUrl::from_local_file(&file.as_ref().into()).to_string()
}

/// `has_files` when the player knows the save as a file, and not as what a game keeps.
fn found(found: &Found, has_files: bool) -> Described {
    let modified = found
        .modified
        .filter(|_| has_files)
        .and_then(|it| it.duration_since(UNIX_EPOCH).ok());
    let file = found.file_name();
    let described = Described::default()
        .text("game", &found.game)
        .text("trainer", &found.trainer)
        .text("file", if has_files { &file } else { "" })
        .with("minutes", &found.played_minutes)
        .with("seen", &found.seen)
        .number("creatures", found.creatures)
        .number("free", found.free)
        .with("damaged", &found.is_damaged);
    match modified {
        // In milliseconds, as a `Date`.
        Some(time) => described.with("modified", &(time.as_secs_f64() * 1000.0)),
        None => described,
    }
}

/// How many `moves` stay, whether the `item` does, or the `refusal`.
fn tell(passage: &Passage) -> Described {
    match passage {
        Ok(cost) => Described::default()
            .number("moves", cost.moves)
            .with("item", &cost.item_stays),
        Err(blocked) => Described::default().text("refusal", reason(*blocked)),
    }
}

fn truth(truth: Truth) -> &'static str {
    match truth {
        Truth::Possible => "possible",
        Truth::Impossible => "impossible",
        Truth::Unsure => "unsure",
        Truth::Copy => "copy",
    }
}

fn by(by: By) -> &'static str {
    match by {
        By::Number => "number",
        By::Name => "name",
        By::Level => "level",
        By::Type => "type",
    }
}

fn order(sorting: Sorting) -> &'static str {
    match (sorting.by, sorting.descending) {
        (By::Number | By::Level, false) => "lowest",
        (By::Number | By::Level, true) => "highest",
        (By::Name, false) => "a",
        (By::Name, true) => "z",
        (By::Type, false) => "first-type",
        (By::Type, true) => "last-type",
    }
}

fn act(act: Act) -> &'static str {
    match act {
        Act::Take => "take",
        Act::Decide => "decide",
        Act::PutDown => "putDown",
        Act::ShowAll => "all",
    }
}

fn question(question: Question) -> &'static str {
    match question {
        Question::Twin(TwinAt::Home) => "twin",
        Question::Twin(TwinAt::Lent) => "lent",
        Question::Twin(TwinAt::Away) => "away",
        Question::Earlier { .. } => "earlier",
    }
}

/// The names that `Words.qml` puts into words.
fn reason(blocked: Blocked) -> &'static str {
    match blocked {
        Blocked::Nowhere => "nowhere",
        Blocked::Damaged => "damaged",
        Blocked::Unreadable => "unreadable",
        Blocked::Twin(_) => "twin",
        Blocked::Earlier(_) => "earlier",
        Blocked::Lent => "lent",
        Blocked::Refused(refusal) => match refusal {
            Refusal::Unknown => "unknown",
            Refusal::Egg => "egg",
            Refusal::Alphabet => "alphabet",
            Refusal::Generation => "generation",
            Refusal::Look => "look",
        },
    }
}

/// The names that `FailureDialog.qml` puts into words.
pub fn failure(desk: &Desk) -> &'static str {
    let failure = match desk.over() {
        Some(Over::Failed(failure)) => failure,
        Some(Over::GivenUp) if desk.has_a_folder() => return "changed",
        Some(Over::GivenUp) => return "played",
        Some(Over::Unfinished) => {
            return match desk.given_up().first().map(|one| one.outcome) {
                Some(Outcome::TakenBack) => "taken-back",
                Some(Outcome::Unknown) => "unknown",
                Some(Outcome::NotReached) | None => "unfinished",
            };
        }
        Some(Over::Options { .. } | Over::Leaving { .. } | Over::Confirming { .. }) | None => {
            return "";
        }
    };
    match failure {
        Failure::Folder => "folder",
        Failure::Game => "game",
        Failure::AlreadyOpen => "open",
        Failure::Absent => "absent",
        Failure::Busy => "busy",
        Failure::Boxes => "boxes",
        Failure::NotGiven => "not-given",
        Failure::NoSpace => "no-space",
        Failure::Refused => "refused",
        Failure::Unanswered => "unanswered",
        Failure::Other => "other",
    }
}
