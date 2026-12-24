use rune::Icon;

macro_rules! glyph {
    ($name:ident, $d:literal) => {
        pub static $name: Icon = Icon {
            name: stringify!($name), view:24.,
            body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" d=""#,$d,r#""/>"#),
        };
    };
}
glyph!(
    SIDEBAR,
    "M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2M9 4v16"
);
glyph!(
    VAULT,
    "M4 3h16v18H4z M12 8a4 4 0 1 0 .01 0M12 6v2m0 8v2M6 12h2m8 0h2"
);
glyph!(FOLDER, "M2 7q0-2 2-2h6l2 2h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2z");
glyph!(HOST, "M3 4h18v6H3zM3 14h18v6H3zM6 7h1M6 17h1");
glyph!(KEY, "M10 12a6 6 0 1 1 3 3l-2 2H8v3H5v2H2v-3zM16 8h.1");
glyph!(PORT, "M3 7h17l-4-4m4 4-4 4M21 17H4l4 4m-4-4 4-4");
glyph!(CODE, "M7 7l-5 5 5 5M17 7l5 5-5 5M14 4l-4 16");
glyph!(KNOWN, "M12 2l8 3v6q0 7-8 11-8-4-8-11V5zM8 12l3 3 5-6");
glyph!(HISTORY, "M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2");
glyph!(
    SETTINGS,
    "M3 7h3m5 0h10M3 17h10m5 0h3M8 5a2 2 0 1 0 .01 0M16 15a2 2 0 1 0 .01 0"
);
glyph!(LOCK, "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3");
glyph!(PLUS, "M5 12h14M12 5v14");
glyph!(MINUS, "M5 12h14");
glyph!(BOOKMARK, "M5 3h14v18l-7-5-7 5z");
glyph!(DOWN, "M5 9l7 7 7-7");
glyph!(UP, "M5 16l7-7 7 7");
glyph!(CLOSE, "M6 6l12 12M6 18L18 6");
glyph!(SEARCH, "M10 3a7 7 0 1 0 .01 0M15 15l6 6");
glyph!(TERMINAL, "M4 5l7 7-7 7M13 18h7");
glyph!(GRID, "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z");
glyph!(LIST, "M4 5h1m4 0h11M4 12h1m4 0h11M4 19h1m4 0h11");
glyph!(EDIT, "M4 16L17 3l4 4L8 20l-5 1zM14 6l4 4");
glyph!(SPLIT, "M3 4h18v16H3zM12 4v16");
glyph!(STACK, "M3 4h18v16H3zM3 12h18");
glyph!(
    UBUNTU,
    "M9 5a8 8 0 0 0-4 4M5 15a8 8 0 0 0 8 5M18 17a8 8 0 0 0-2-12M12 2a1.5 1.5 0 1 0 .01 0M4 10.5a1.5 1.5 0 1 0 .01 0M16 18a1.5 1.5 0 1 0 .01 0"
);
glyph!(
    DEBIAN,
    "M13 22C1 17 2 3 12 3c10 0 10 13 2 13-6 0-6-8-1-8 4 0 4 5 1 5"
);
glyph!(
    MAC,
    "M12 7C5 3 1 10 6 18q3 5 6 2 4 3 7-4-5-4 0-8-3-3-7-1M12 5q0-3 4-4-1 4-4 4"
);
