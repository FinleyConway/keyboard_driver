use super::cell::Cell;

#[rustfmt::skip]
pub const ROWS: [&[Cell]; 6] = [
    // 0: Function row
    &[
        Cell::k("Esc", 1), Cell::gap(0.25),
        Cell::k("F1", 2),  Cell::k("F2", 3),  Cell::k("F3", 4),  Cell::k("F4", 5),
        Cell::gap(0.25),
        Cell::k("F5", 6),  Cell::k("F6", 7),  Cell::k("F7", 8),  Cell::k("F8", 9),
        Cell::gap(0.25),
        Cell::k("F9", 10), Cell::k("F10", 11), Cell::k("F11", 12), Cell::k("F12", 13),
    ],

    // 1: Number row
    &[
        Cell::k("`", 19), Cell::k("1", 20), Cell::k("2", 21), Cell::k("3", 22),
        Cell::k("4", 23), Cell::k("5", 24), Cell::k("6", 25), Cell::k("7", 26),
        Cell::k("8", 27), Cell::k("9", 28), Cell::k("0", 29), Cell::k("-", 30),
        Cell::k("=", 31),
        Cell::kw("Backspace", 103, 2.0), Cell::k("Del", 119),
    ],

    // 2: QWERTY row
    &[
        Cell::kw("Tab", 37, 1.5),
        Cell::k("Q", 38), Cell::k("W", 39), Cell::k("E", 40),
        Cell::k("R", 41), Cell::k("T", 42), Cell::k("Y", 43),
        Cell::k("U", 44), Cell::k("I", 45), Cell::k("O", 46),
        Cell::k("P", 47), Cell::k("[", 48), Cell::k("]", 49),
        Cell::kw("\\", 67, 1.5), Cell::k("PgUp", 118),
    ],

    // 3: Home row
    &[
        Cell::kw("Caps", 55, 1.75),
        Cell::k("A", 56), Cell::k("S", 57), Cell::k("D", 58),
        Cell::k("F", 59), Cell::k("G", 60), Cell::k("H", 61),
        Cell::k("J", 62), Cell::k("K", 63), Cell::k("L", 64),
        Cell::k(";", 65), Cell::k("'", 66),
        Cell::kw("Enter", 85, 2.25), Cell::k("PgDn", 121),
    ],

    // 4: Bottom letter row
    &[
        Cell::kw("LShift", 73, 2.25),
        Cell::k("Z", 74), Cell::k("X", 75), Cell::k("C", 76),
        Cell::k("V", 77), Cell::k("B", 78), Cell::k("N", 79),
        Cell::k("M", 80), Cell::k(",", 81), Cell::k(".", 82),
        Cell::k("/", 83),
        Cell::kw("RShift", 84, 1.75),
        Cell::k("Up", 101), Cell::k("End", 120),
    ],

    // 5: Modifiers, spacebar and arrows
    &[
        Cell::kw("Ctrl", 91, 1.25),
        Cell::kw("Win", 92, 1.25),
        Cell::kw("LAlt", 93, 1.25),
        Cell::kw("Space", 94, 6.25),
        Cell::k("RAlt", 95), Cell::k("Fn", 96),
        Cell::gap(1.0),
        Cell::k("Left", 99), Cell::k("Down", 100), Cell::k("Right", 102),
    ],
];
