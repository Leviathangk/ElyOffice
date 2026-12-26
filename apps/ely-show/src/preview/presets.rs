//! What each of the kernel's presets does to an object.

use super::timeline::{Look, Place, Run};

/// The ease the kernel's presets mostly use.
fn ease(p: f32) -> f32 {
    p * p * (3.0 - 2.0 * p)
}

/// Whether `direction` names `side`: from-left, to-bottom-left.
fn names(direction: &str, side: &str) -> bool {
    direction.split('-').any(|word| word == side)
}

/// How far `at` flies to leave; downward unless told.
fn away(direction: &str, (x, y, w, h): Place) -> (f32, f32) {
    let toward = |side| names(direction, side);
    let across = match (toward("left"), toward("right")) {
        (true, _) => -(x + w),
        (_, true) => 1.0 - x,
        _ => 0.0,
    };
    let down = match (toward("top"), toward("bottom")) {
        (true, _) => -(y + h),
        (_, true) => 1.0 - y,
        _ if across == 0.0 => 1.0 - y,
        _ => 0.0,
    };
    (across, down)
}

/// What a wipe shows; `out` takes that side first.
fn wiped(direction: &str, p: f32, out: bool, (x, y, w, h): Place) -> Place {
    let (from, to) = if out { (p, 1.0) } else { (0.0, p) };
    let toward = |side| names(direction, side);
    let (l, t, r, b) = if toward("left") {
        (from, 0.0, to, 1.0)
    } else if toward("right") {
        (1.0 - to, 0.0, 1.0 - from, 1.0)
    } else if toward("top") {
        (0.0, from, 1.0, to)
    } else {
        (0.0, 1.0 - to, 1.0, 1.0 - from)
    };
    // An uncut side shows a shadow past it too.
    let low = |cut: f32, start: f32, size: f32| if cut > 0.0 { start + size * cut } else { 0.0 };
    let high = |cut: f32, start: f32, size: f32| if cut < 1.0 { start + size * cut } else { 1.0 };
    (low(l, x, w), low(t, y, h), high(r, x, w), high(b, y, h))
}

/// An entrance at progress `p`: 0 hidden, 1 in place.
fn entrance(kind: &str, direction: &str, p: f32, at: Place) -> Look {
    let p = ease(p.clamp(0.0, 1.0));
    let faded = Look {
        opacity: p,
        ..Look::SHOWN
    };
    let left = 1.0 - p;
    match kind {
        "appear" => Look::SHOWN,
        "fly-in" => {
            let (across, down) = away(direction, at);
            Look {
                shift: (across * left, down * left),
                ..Look::SHOWN
            }
        }
        "wipe" => Look {
            clip: wiped(direction, p, false, at),
            ..Look::SHOWN
        },
        "zoom" => Look {
            scale: (p, p),
            ..Look::SHOWN
        },
        "fade-in-and-zoom" => Look {
            scale: (p, p),
            ..faded
        },
        "float" | "ascend" => Look {
            shift: (0.0, left * 0.1),
            ..faded
        },
        "descend" => Look {
            shift: (0.0, left * -0.1),
            ..faded
        },
        // Also for any Ely does not draw (#273).
        _ => faded,
    }
}

/// An exit at progress `p`: its entrance backward, or nearly.
fn exit(kind: &str, direction: &str, p: f32, at: Place) -> Look {
    let entered = match kind {
        // The named side goes first, not last.
        "wipe" => {
            return Look {
                clip: wiped(direction, ease(p), true, at),
                ..Look::SHOWN
            };
        }
        "disappear" => "appear".to_string(),
        // Up and away, where the entrance came up.
        "ascend" => "descend".to_string(),
        "descend" => "ascend".to_string(),
        kind => kind.replace("-out", "-in"),
    };
    entrance(&entered, direction, 1.0 - p, at)
}

/// What `run` at progress `p` makes of what lies `at`.
pub fn look(run: &Run, p: f64, at: Place) -> Look {
    // Before and after, `turn` alone tells.
    if !(0.0..1.0).contains(&p) {
        return Look::SHOWN;
    }
    let p = p as f32;
    let kind = (run.preset.strip_prefix("ooo-"))
        .and_then(|rest| rest.split_once('-'))
        .map_or("", |(_, kind)| kind);
    match (run.class.as_str(), kind) {
        ("entrance", kind) => entrance(kind, &run.direction, p, at),
        ("exit", kind) => exit(kind, &run.direction, p, at),
        ("emphasis", "grow-and-shrink") => {
            let large = 1.0 + 0.5 * (1.0 - (2.0 * p - 1.0).abs());
            Look {
                scale: (large, large),
                ..Look::SHOWN
            }
        }
        ("emphasis", "blink") if p < 0.5 => Look::HIDDEN,
        // Not drawn: the object stays as it is.
        _ => Look::SHOWN,
    }
}
