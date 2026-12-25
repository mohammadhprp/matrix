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
glyph!(
    ID_CARD,
    "M3 5h18v14H3zM7 10a2 2 0 1 0 .01 0M5 16c0-2 4-2 4 0M14 9h4M14 13h4M14 16h3"
);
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
glyph!(TRASH, "M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14M10 11v6M14 11v6");
glyph!(CLOSE, "M6 6l12 12M6 18L18 6");
glyph!(SEARCH, "M10 3a7 7 0 1 0 .01 0M15 15l6 6");
glyph!(TERMINAL, "M4 5l7 7-7 7M13 18h7");
glyph!(GRID, "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z");
glyph!(LIST, "M4 5h1m4 0h11M4 12h1m4 0h11M4 19h1m4 0h11");
glyph!(EDIT, "M4 16L17 3l4 4L8 20l-5 1zM14 6l4 4");
glyph!(SPLIT, "M3 4h18v16H3zM12 4v16");
glyph!(STACK, "M3 4h18v16H3zM3 12h18");
glyph!(
    ROCKET,
    "M13 3c4 1 7 4 8 8-2 4-5 7-9 9l-3-3 4-14zM9 17l-2 4M7 15l-4 2M12 12h.01"
);
glyph!(LOADER, "M12 3a9 9 0 1 0 9 9");
glyph!(CHECK, "M5 12l4 4L19 6");
glyph!(WARN, "M12 3l9 16H3zM12 9v5M12 17h.01");
glyph!(
    EYE_OFF,
    "M3 3l18 18M10 5c5-.5 12 7 12 7s-2 3-5 5M6 7c-2 1-4 5-4 5s4 7 10 7c2 0 4-.5 5-1M9 9a3 3 0 0 0 4 4"
);
glyph!(LOCAL, "M4 4h16v16H4zM4 9h16M8 6.5h.01");
glyph!(UPLOAD, "M12 16V4M7 9l5-5 5 5M4 20h16");
glyph!(DOWNLOAD, "M12 4v12M7 11l5 5 5-5M4 20h16");
glyph!(REFRESH, "M20 11a8 8 0 1 0-2 6M20 5v6h-6");
glyph!(CHEVRON_RIGHT, "M9 5l7 7-7 7");
glyph!(CHEVRON_LEFT, "M15 5l-7 7 7 7");
glyph!(FILE, "M6 3h8l4 4v14H6zM14 3v4h4");
glyph!(FILTER, "M3 5h18l-7 8v6l-4-2v-4z");
glyph!(HOME, "M3 11l9-8 9 8M5 10v10h14V10");
glyph!(
    UBUNTU,
    "M12 3a9 9 0 1 0 .01 0M12 5.2v2.4M5.9 15.8l2-1.2M18.1 15.8l-2-1.2"
);
glyph!(
    DEBIAN,
    "M13 22C1 17 2 3 12 3c10 0 10 13 2 13-6 0-6-8-1-8 4 0 4 5 1 5"
);
glyph!(
    MAC,
    "M12 7C5 3 1 10 6 18q3 5 6 2 4 3 7-4-5-4 0-8-3-3-7-1M12 5q0-3 4-4-1 4-4 4"
);
glyph!(
    FREEBSD,
    "M4 20c2-2 3-5 3-8a5 5 0 0 1 10 0c0 3 1 6 3 8M9 8l-2-3M15 8l2-3M9 14h.01M15 14h.01"
);
glyph!(
    WINDOWS,
    "M3 5l8-1v7H3zM13 3.7l8-1v8.3h-8zM3 13h8v7l-8-1zM13 13h8v8.3l-8-1z"
);
