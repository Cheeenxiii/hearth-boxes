//! The orders in which creatures can be put.

use std::cmp::Ordering;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::family::Description;

/// The types, in the order of the games.
pub const TYPES: [&str; 17] = [
    "normal", "fighting", "flying", "poison", "ground", "rock", "bug", "ghost", "steel", "fire",
    "water", "grass", "electric", "psychic", "ice", "dragon", "dark",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By {
    /// That of their kind.
    #[default]
    Number,
    Name,
    Level,
    Type,
}

impl By {
    pub const ALL: [Self; 4] = [Self::Number, Self::Name, Self::Level, Self::Type];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sorting {
    pub by: By,
    pub descending: bool,
}

impl Sorting {
    /// The strongest first, and otherwise from the start.
    pub fn of(by: By) -> Self {
        Self {
            by,
            descending: by == By::Level,
        }
    }

    /// Sorts creatures, and leaves those that are alike in the order in which they are.
    pub fn sort<T>(self, creatures: &mut [T], describe: impl Fn(&T) -> &Description) {
        creatures.sort_by_cached_key(|one| Key::of(self, describe(one)));
    }
}

/// What a creature is compared by: the eggs come last, for what is inside is not known.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    egg: bool,
    main: Directed,
    number: u32,
    form: u32,
}

#[derive(PartialEq, Eq)]
struct Directed {
    value: Value,
    descending: bool,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Value {
    Nothing,
    Number(u32),
    Name(String),
    Types(Vec<usize>),
}

impl Key {
    fn of(sorting: Sorting, one: &Description) -> Self {
        let value = match sorting.by {
            _ if one.egg => Value::Nothing,
            By::Number => Value::Number(one.number),
            By::Name => Value::Name(plain(one.name())),
            By::Level => Value::Number(one.level),
            By::Type => {
                let rank = |name: &String| TYPES.iter().position(|known| known == name);
                Value::Types(one.types.iter().filter_map(rank).collect())
            }
        };
        let (number, form) = if one.egg {
            (0, 0)
        } else {
            (one.number, one.form)
        };
        Self {
            egg: one.egg,
            main: Directed {
                value,
                descending: sorting.descending,
            },
            number,
            form,
        }
    }
}

impl Ord for Directed {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = self.value.cmp(&other.value);
        if self.descending {
            order.reverse()
        } else {
            order
        }
    }
}

impl PartialOrd for Directed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Without capitals and accents, as a dictionary compares words.
pub fn plain(name: &str) -> String {
    name.nfd()
        .filter(|one| !is_combining_mark(*one))
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::{Checkup, Verdict};

    fn creature(species: &str, number: u32, level: u32, types: &[&str]) -> Description {
        Description {
            identity: String::new(),
            number,
            form: 0,
            species: species.to_owned(),
            nickname: None,
            level,
            types: types.iter().map(|one| (*one).to_owned()).collect(),
            gender: None,
            nature: None,
            ability: None,
            item: None,
            shiny: false,
            egg: false,
            origin: None,
            met: None,
            trainer: String::new(),
            moves: Vec::new(),
            move_types: Vec::new(),
            stats: Vec::new(),
            genes: Vec::new(),
            max_gene: 31,
            max_name: 10,
            training: Vec::new(),
            checkup: Checkup {
                verdict: Verdict::Possible,
                wrong: Vec::new(),
            },
            evolution: None,
        }
    }

    #[test]
    fn creatures_follow_the_order() {
        let mut egg = creature("Abra", 63, 1, &["psychic"]);
        egg.egg = true;
        let all = [
            egg,
            creature("zubat", 41, 9, &["poison", "flying"]),
            creature("Évoli", 133, 9, &["normal"]),
            creature("Ekans", 23, 12, &["poison"]),
            creature("Fouinar", 162, 3, &["normal"]),
        ];
        let sorted = |by, descending| {
            let mut all: Vec<_> = all.iter().collect();
            Sorting { by, descending }.sort(&mut all, |one| one);
            all.iter().map(|one| one.number).collect::<Vec<_>>()
        };
        assert_eq!(sorted(By::Number, false), [23, 41, 133, 162, 63]);
        assert_eq!(sorted(By::Name, false), [23, 133, 162, 41, 63]);
        assert_eq!(sorted(By::Name, true), [41, 162, 133, 23, 63]);
        // Those that are equal go by number, whichever way the others go.
        assert_eq!(sorted(By::Level, true), [23, 41, 133, 162, 63]);
        assert_eq!(sorted(By::Level, false), [162, 41, 133, 23, 63]);
        assert_eq!(sorted(By::Type, false), [133, 162, 23, 41, 63]);
    }
}
