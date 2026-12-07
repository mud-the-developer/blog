use std::{env, error::Error, fs, path::PathBuf};

use island_core::{
    Note, Snapshot,
    i18n::Lang,
    island::{AppEvent, AppState, Listing, Row, UiMode, reduce},
};
use island_draw::{Drawn, Fonts, IslandView, Pixmap, SHOULDER, draw_island, open_height};
use island_platform::{COMPACT, OPEN, default_fonts};

const SCALE: f32 = 3.0;
const FONT_PX: f32 = 16.0;
const GROUP: &str = "Build";
const NEWEST: &str = "Build passed";
const OLDEST: &str = "Build started";

fn fixture_fonts() -> Result<Fonts, Box<dyn Error>> {
    if !cfg!(target_os = "linux") {
        return Err("this fixture requires Linux and the upstream Noto Sans faces".into());
    }
    let (regular, bold) = default_fonts();
    // Use the default Latin faces only, so optional CJK fonts cannot change the English stills.
    let (regular, bold) = (&regular[..1], &bold[..1]);
    for face in regular.iter().chain(bold) {
        fs::File::open(&face.path)
            .map_err(|err| format!("required font {}: {err}", face.path.display()))?;
    }
    let fonts = Fonts::new(regular, bold);
    if fonts.is_empty() {
        return Err("could not load the upstream Noto Sans faces".into());
    }
    Ok(fonts)
}

fn apply(state: &AppState, event: AppEvent) -> AppState {
    let (next, effects) = reduce(state, event);
    assert!(
        effects.is_empty(),
        "unexpected fixture effects: {effects:?}"
    );
    next
}

fn draw_frame(state: &AppState, fonts: &mut Fonts, height: u32) -> (Pixmap, Drawn) {
    let (w, h) = match state.mode {
        UiMode::Compact => COMPACT,
        UiMode::Open => (OPEN.0, open_height(state, OPEN.1)),
    };
    let (w, h) = (w * SCALE, h * SCALE);
    let width = (OPEN.0 + 2.0 * SHOULDER) * SCALE;
    assert_eq!((width, h), (1434.0, height as f32));
    let mut pixmap = Pixmap::new(width as u32, h as u32).expect("fixture dimensions fit a pixmap");
    // Draw directly at the native spring targets, with no live clock or pointer highlight.
    let drawn = draw_island(
        &mut pixmap,
        fonts,
        &IslandView {
            state,
            lang: Lang::En,
            w,
            h,
            compact_h: COMPACT.1 * SCALE,
            open_h: OPEN.1 * SCALE,
            scale: SCALE,
            font_px: FONT_PX,
            now: 0,
            pointer: None,
        },
    );
    assert_eq!(drawn.rect, ((width - w) / 2.0, 0.0, w, h));
    (pixmap, drawn)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(output), None) = (args.next(), args.next()) else {
        return Err("usage: rusty-island-fixture OUTPUT_DIR".into());
    };
    let output = PathBuf::from(output);
    let mut fonts = fixture_fonts()?;
    fs::create_dir_all(&output)?;

    let note = |id, title: &str| Note {
        id,
        app: GROUP.into(),
        title: title.into(),
        ..Note::default()
    };
    let snapshot = Snapshot {
        app: "Terminal".into(),
        workspaces: ["1", "2", "3"].map(String::from).into(),
        notes: vec![note(2, NEWEST), note(1, OLDEST)],
        ..Snapshot::default()
    };
    let state = apply(
        &AppState::default(),
        AppEvent::SnapshotUpdated {
            snapshot,
            now_ms: 0,
        },
    );
    assert_eq!(state.mode, UiMode::Compact);
    assert_eq!(state.listing(), Listing::None);
    let (compact, _) = draw_frame(&state, &mut fonts, 84);
    compact.save_png(output.join("compact.png"))?;

    let state = apply(&state, AppEvent::HoverChanged(true));
    assert!(matches!(
        state.rows().as_slice(),
        [Row::Stack { app: GROUP, newest, count: 2 }] if newest.title == NEWEST
    ));
    let (stack, drawn) = draw_frame(&state, &mut fonts, 333);
    // The illustrated pointer lands here, inside the Build card, not its clear button.
    let event = drawn
        .at(218.0 * SCALE, 68.0 * SCALE)
        .expect("the pointer lands on a native click target");
    assert_eq!(event, &AppEvent::ToggleGroup { app: GROUP.into() });
    stack.save_png(output.join("stack.png"))?;

    let state = apply(&state, event.clone());
    assert!(matches!(
        state.rows().as_slice(),
        [Row::Head { app: GROUP, count: 2 }, Row::Note(first), Row::Note(second)]
            if (first.id, first.title.as_str(), second.id, second.title.as_str())
                == (2, NEWEST, 1, OLDEST)
    ));
    let (expanded, _) = draw_frame(&state, &mut fonts, 576);
    expanded.save_png(output.join("expanded.png"))?;
    Ok(())
}
