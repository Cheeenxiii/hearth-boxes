pragma Singleton

import QtQuick
import Hearth.Design

// The words for what `src/bridge/view.rs` names.
QtObject {
    function name(creature: var): string {
        if (!creature)
            return "";
        return creature.egg ? qsTr("Egg") : creature.name ?? "";
    }

    function level(creature: var): string {
        //: %1 is a level.
        return creature.egg ? "" : qsTr("lv. %1").arg(creature.level);
    }

    function count(count: int): string {
        return qsTr("%n Pokémon in your boxes", "", count);
    }

    // A save does not always tell which one of two games wrote it. The console gives a title, which
    // is already in words.
    function game(name: string): string {
        switch (name) {
        case "red-blue":
            return qsTr("Red or Blue");
        case "yellow":
            return qsTr("Yellow");
        case "gold-silver":
            return qsTr("Gold or Silver");
        case "crystal":
            return qsTr("Crystal");
        case "ruby-sapphire":
            return qsTr("Ruby or Sapphire");
        case "emerald":
            return qsTr("Emerald");
        case "firered-leafgreen":
            return qsTr("FireRed or LeafGreen");
        case "diamond-pearl":
            return qsTr("Diamond or Pearl");
        case "platinum":
            return qsTr("Platinum");
        case "heartgold-soulsilver":
            return qsTr("HeartGold or SoulSilver");
        case "black-white":
            return qsTr("Black or White");
        case "black-2-white-2":
            return qsTr("Black 2 or White 2");
        case "colosseum-xd":
            return qsTr("Colosseum or XD");
        default:
            return name;
        }
    }

    function type(name: string): string {
        switch (name) {
        case "normal":
            return qsTr("Normal");
        case "fighting":
            return qsTr("Fighting");
        case "flying":
            return qsTr("Flying");
        case "poison":
            return qsTr("Poison");
        case "ground":
            return qsTr("Ground");
        case "rock":
            return qsTr("Rock");
        case "bug":
            return qsTr("Bug");
        case "ghost":
            return qsTr("Ghost");
        case "steel":
            return qsTr("Steel");
        case "fire":
            return qsTr("Fire");
        case "water":
            return qsTr("Water");
        case "grass":
            return qsTr("Grass");
        case "electric":
            return qsTr("Electric");
        case "psychic":
            return qsTr("Psychic");
        case "ice":
            return qsTr("Ice");
        case "dragon":
            return qsTr("Dragon");
        case "dark":
            return qsTr("Dark");
        default:
            return "";
        }
    }

    // Whether a real game could have made a creature, in a few words.
    function truth(truth: string): string {
        switch (truth) {
        case "possible":
            return qsTr("Possible in a real game");
        case "unsure":
            return qsTr("Can't be confirmed");
        case "copy":
            return qsTr("Copy made for this game");
        default:
            return qsTr("Impossible in a real game");
        }
    }

    // Those of its values, in the order in which `src/bridge/view.rs` gives them.
    readonly property list<string> stats: [qsTr("HP"), qsTr("Attack"), qsTr("Defense"), qsTr("Sp. Atk"), qsTr("Sp. Def"), qsTr("Speed")]

    // What creatures are sorted by.
    function sorting(by: string): string {
        switch (by) {
        case "number":
            return qsTr("Number");
        case "name":
            return qsTr("Name");
        case "level":
            return qsTr("Level");
        default:
            return qsTr("Type");
        }
    }

    function order(order: string): string {
        switch (order) {
        case "lowest":
            return qsTr("Lowest first");
        case "highest":
            return qsTr("Highest first");
        case "a":
            return qsTr("A to Z");
        case "z":
            return qsTr("Z to A");
        case "first-type":
            //: %1 is the type that comes first.
            return qsTr("%1 first").arg(type("normal"));
        default:
            //: %1 is the type that comes first.
            return qsTr("%1 first").arg(type("dark"));
        }
    }

    // The name that the player gave to a box, or its number.
    function box(box: var): string {
        //: %1 is a number.
        return box.name.trim() || qsTr("Box %1").arg(box.index + 1);
    }

    // With its game, if it is not one of the player's own.
    function whichBox(box: var): string {
        //: %1 is a box, %2 a game.
        return box.game ? qsTr("%1, %2").arg(Words.box(box)).arg(game(box.game)) : Words.box(box);
    }

    // Why a creature cannot go to a game, in a line.
    function refusal(reason: string, name: string, game: string): string {
        switch (reason) {
        case "unknown":
            //: %1 is a creature, %2 a game.
            return qsTr("%1 doesn't exist in %2").arg(name).arg(game);
        case "egg":
            return qsTr("An egg can't leave its game");
        case "alphabet":
            //: %1 is a creature, %2 a game.
            return qsTr("%2 can't write the name of %1").arg(name).arg(game);
        case "generation":
            //: %1 is a creature, %2 a game.
            return qsTr("%1 can't go to %2 yet").arg(name).arg(game);
        case "look":
            //: %1 is a creature, %2 a game.
            return qsTr("The look of %1 doesn't exist in %2").arg(name).arg(game);
        case "lent":
            //: %1 is a creature.
            return qsTr("%1 is already in another game").arg(name);
        case "damaged":
            //: %1 is a game.
            return qsTr("The save of %1 is damaged").arg(game);
        case "unreadable":
            return qsTr("This box holds a Pokémon that can't be read, so it stays closed");
        case "twin":
            //: %1 is a creature.
            return qsTr("%1 may be there twice").arg(name);
        case "earlier":
            //: %1 is a creature.
            return qsTr("%1 comes from an earlier save").arg(name);
        default:
            //: %1 is a creature.
            return qsTr("%1 has no place there").arg(name);
        }
    }

    // What a key of the on-screen keyboard without a label reads, empty for one that shows an icon.
    function keyWord(kind: int, symbols: bool): string {
        switch (kind) {
        case TextEntryView.PageKey:
            //: On the key of the on-screen keyboard that shows the letters again.
            return symbols ? qsTr("abc") : "#+=";
        case TextEntryView.SpaceKey:
            //: On the space bar of the on-screen keyboard.
            return qsTr("Space");
        case TextEntryView.DoneKey:
            //: On the key of the on-screen keyboard that accepts the text.
            return qsTr("Done");
        default:
            return "";
        }
    }

    // How a key of the on-screen keyboard is spoken.
    function keyName(kind: int, label: string, shift: int, symbols: bool): string {
        switch (kind) {
        case TextEntryView.ArrangementKey:
            //: The spoken name of the key that changes where the letters of the on-screen keyboard stand. %1 is where they stand: "AZERTY".
            return qsTr("Keyboard layout: %1").arg(label);
        case TextEntryView.BackspaceKey:
            //: The spoken name of the key that erases the character before.
            return qsTr("Backspace");
        case TextEntryView.ShiftKey:
            if (shift === TextEntryView.ShiftLock)
                //: The spoken name of the Shift key while all letters are capitals.
                return qsTr("Shift, locked");
            if (shift === TextEntryView.ShiftOnce)
                //: The spoken name of the Shift key while the next letter is a capital.
                return qsTr("Shift, on");
            return qsTr("Shift");
        case TextEntryView.PageKey:
            //: The spoken names of the key that changes the page of the keyboard.
            return symbols ? qsTr("Letters") : qsTr("Symbols");
        case TextEntryView.LeftKey:
            //: The spoken name of the key that moves the caret in the text.
            return qsTr("Caret left");
        case TextEntryView.RightKey:
            //: The spoken name of the key that moves the caret in the text.
            return qsTr("Caret right");
        default:
            return keyWord(kind, symbols);
        }
    }

    function day(milliseconds: real): string {
        const date = new Date(milliseconds);
        const midnight = new Date();
        midnight.setHours(0, 0, 0, 0);
        const days = Math.ceil((midnight - date) / 86400000);
        if (days <= 0)
            return qsTr("Today");
        if (days === 1)
            return qsTr("Yesterday");
        return date.toLocaleDateString(Qt.locale(), Locale.ShortFormat);
    }

    function played(minutes: int): string {
        const rest = String(minutes % 60).padStart(2, "0");
        //: %1 is hours, %2 minutes.
        return qsTr("%1 h %2").arg(Math.floor(minutes / 60)).arg(rest);
    }
}
