//! What the formula box makes of LaTeX, or refuses.

use super::*;

mod kernel;

#[track_caller]
fn reads(latex: &str, star: &str) {
    assert_eq!(starmath(latex).as_deref(), Ok(star), "{latex}");
}

#[track_caller]
fn refuses(latex: &str, why: Refusal) {
    assert_eq!(starmath(latex), Err(why), "{latex}");
}

fn command(name: &str) -> Refusal {
    Refusal::Command(name.into())
}

#[test]
fn letters_stand_apart_and_digits_together() {
    reads("in", "i n");
    reads("ab12.5x", "a b 12.5 x");
    reads("12^2", "12 ^ {2}");
    reads("1.5^2x", "1.5 ^ {2} x");
    reads("2.", "2 \".\"");
    reads("αβ中", "α β 中");
}

#[test]
fn structures_carry_their_own_braces() {
    reads("\\frac{a}{b}", "{{a} over {b}}");
    reads("\\dfrac12", "{{1} over {2}}");
    reads("\\binom{n}{k}", "left ( binom {n} {k} right )");
    reads("\\sqrt{x}^2", "{sqrt {x}} ^ {2}");
    reads("\\sqrt[3]{x}", "{nroot {3} {x}}");
    reads("\\hat{x}^2", "{hat {x}} ^ {2}");
    reads("x^2_i", "x _ {i} ^ {2}");
    reads("x'", "x ^ {\"′\"}");
    reads("{}^2x", "{} ^ {2} x");
}

#[test]
fn no_operand_is_missing() {
    reads("a+", "a + {}");
    reads("=b", "{} = b");
    reads("-b", "- b");
    reads("a=-b", "a = - b");
    reads("a==b", "a = {} = b");
    reads("\\sum", "sum {}");
    reads("\\neg", "neg {}");
    reads("\\sum=1", "sum {} = 1");
}

#[test]
fn limits_go_above_and_below() {
    reads("\\sum_{i=1}^n i", "sum csub {i = 1} csup {n} i");
    reads("\\int_0^1 f\\,dx", "int csub {0} csup {1} f ` d x");
    reads("\\int\\limits_0^1 f", "int csub {0} csup {1} f");
    reads("\\lim_{x\\to0} f", "lim csub {x rightarrow 0} f");
    reads("\\sum^n -x", "sum csup {n} - x");
    reads("\\max_{x} f", "\"max\" csub {x} f");
    reads("\\log_2 x", "log _ {2} x");
}

#[test]
fn brackets_pair_or_stand_alone() {
    reads("(a+b)^2", "( a + b ) ^ {2}");
    reads("((a))", "( ( a ) )");
    reads("(0,1]", "\\( 0 \",\" 1 \\]");
    reads("\\{a\\}", "lbrace a rbrace");
    reads("|x|", "\\lline x \\lline");
    reads(
        "\\left\\{ a \\middle| b \\right.",
        "left lbrace a mline b right none",
    );
    reads("\\left|a+\\right|", "left lline a + {} right rline");
}

#[test]
fn expanded_commands_come_back() {
    reads("a\\ne b", "a <> b");
    reads("a\\notin b", "a notin b");
    reads("\\vdots\\cdots", "dotsvert dotsaxis");
    reads("a\\implies b", "a ~ drarrow ~ b");
}

#[test]
fn words_and_fonts() {
    reads("\\text{if x}", "\"if x\"");
    reads("\\operatorname{rank} A", "\"rank\" A");
    reads("\\mathrm{d}x", "\"d\" x");
    reads("\\mathbb{R}", "setR");
    reads("\\mathbf{x}", "{bold nitalic {x}}");
    reads("50\\%", "50 \"%\"");
    reads("\\Gamma\\varphi", "%GAMMA %varphi");
}

#[test]
fn matrices_fill_their_short_rows() {
    reads(
        "\\begin{pmatrix}a&b\\\\c\\end{pmatrix}",
        "left ( {matrix {{{a}} # {{b}} ## {{c}} # {}}} right )",
    );
}

#[test]
fn a_refusal_names_what_the_user_wrote() {
    refuses("a+\\mathcal{L}", command("\\mathcal"));
    refuses("\\foo", command("\\foo"));
    refuses("\\def\\a{b}\\a", command("\\def"));
    refuses("\\mathbb{K}", command("\\mathbb"));
    refuses("\\Longrightarrow", command("\\Longrightarrow"));
    refuses(
        "\\begin{align}a\\end{align}",
        Refusal::Environment("align".into()),
    );
    refuses("\\text{a \"b\"}", Refusal::Sign('"'));
    refuses("α}", Refusal::Invalid(Some(2)));
}

#[test]
fn dollar_signs_and_spaces_around_it_count_only_as_places() {
    for text in ["$ x+1 $", "$$x+1$$", " $x+1$ "] {
        reads(text, "x + 1");
    }
    for (text, at) in [("  a}", 4), ("$a}$", 3), (" $$ a}$$", 6), (" $a", 2)] {
        refuses(text, Refusal::Invalid(Some(at)));
    }
}

#[test]
fn what_shows_nothing_is_empty() {
    for nothing in [
        "",
        "  ",
        "\\!",
        "\\displaystyle",
        "%a",
        "{}",
        "{\\!}",
        "\\,",
        "\\quad",
        "\\ ",
        "~",
        "{\\,}^{\\;}",
        "\\text{ }",
        "\\mathbf{\\,}",
        "\\left.\\,\\right.",
        "\\begin{matrix}\\,&\\\\&\\quad\\end{matrix}",
        "\\begin{matrix}\\end{matrix}",
    ] {
        refuses(nothing, Refusal::Empty);
    }
    reads("a\\!", "a");
    reads("a\\ ", "a ~");
    for shows in [
        "\\frac{}{}",
        "\\sqrt{}",
        "\\hat{}",
        "\\overline{}",
        "\\left(\\right.",
        "\\left.\\middle|\\right.",
        "\\sum",
        "(",
        "7",
        "\\text{a}",
        "\\mathbb{R}",
        "\\begin{matrix}\\,&a\\end{matrix}",
    ] {
        assert!(starmath(shows).is_ok(), "{shows}");
    }
}

/// Twice the work a level would never end here.
#[test]
fn nested_scripts_are_told_once() {
    let nested = |open: &str, close: &str| format!("{}x{}", open.repeat(30), close.repeat(30));
    reads(&nested("x^{", "}"), &nested("x ^ {", "}"));
    reads(&nested("(^{", "}"), &nested("\\( ^ {", "}"));
}

/// Too long a chain ends the kernel.
#[test]
fn too_many_operators_are_refused() {
    let sum = |terms: usize| format!("{}x", "x+".repeat(terms));
    assert!(starmath(&sum(400)).is_ok());
    refuses(&sum(500), Refusal::Other);
    assert!(starmath(&format!("{}x", "\\sum ".repeat(100))).is_ok());
    refuses(&format!("{}x", "\\sum ".repeat(125)), Refusal::Other);
    refuses(
        &format!("\\frac{{{}}}{{{}}}", sum(250), sum(250)),
        Refusal::Other,
    );
}

/// The parser makes the same operators of other spellings.
#[test]
fn operators_count_however_they_are_typed() {
    for (typed, star, most) in [("∑", "sum ", 123), ("∫", "int ", 123)] {
        let chain = |links: usize| format!("{}x", typed.repeat(links));
        reads(&chain(most), &format!("{}x", star.repeat(most)));
        refuses(&chain(most + 1), Refusal::Other);
    }
    // The parser spells these out, and stops at a thousand.
    for typed in ["x\\ne ", "x≠", "x\\notin ", "x∉"] {
        assert!(starmath(&typed.repeat(150)).is_ok(), "{typed}");
        refuses(&typed.repeat(1200), Refusal::Other);
    }
    assert!(starmath(&format!("x{}", "⁺".repeat(400))).is_ok());
    refuses(&format!("x{}", "⁺".repeat(500)), Refusal::Other);
}

#[test]
fn a_matrix_filled_up_has_a_most() {
    let rows = |across: usize, down: usize| {
        let first = vec!["a"; across].join("&");
        format!(
            "\\begin{{matrix}}{first}{}\\end{{matrix}}",
            "\\\\a".repeat(down - 1)
        )
    };
    for (across, down) in [(32, 32), (1024, 1), (1, 1024)] {
        let star = starmath(&rows(across, down)).expect("it fits");
        assert_eq!(star.matches(" # ").count(), (across - 1) * down);
    }
    for (across, down) in [(33, 32), (1025, 1), (1, 1025), (1000, 1000)] {
        refuses(&rows(across, down), Refusal::Other);
    }
}

#[test]
fn a_text_too_long_is_not_read() {
    assert!(starmath(&"文".repeat(LONGEST)).is_ok());
    refuses(&"文".repeat(LONGEST + 1), Refusal::Other);
}

/// Looking ahead from each takes far longer.
#[test]
fn brackets_are_paired_in_one_pass() {
    reads(&"(".repeat(LONGEST), &["\\("; LONGEST].join(" "));
    reads(&"()".repeat(LONGEST / 2), &["(  )"; LONGEST / 2].join(" "));
    reads("([)]", "( \\[ ) \\]");
    reads("((a)", "\\( ( a )");
    reads("(^2(a)", "\\( ^ {2} ( a )");
}

#[test]
fn deep_nesting_is_refused_not_followed() {
    for (open, close) in [("{", "}"), ("(", ")"), ("\\sqrt{", "}"), ("x^{", "}")] {
        let nested = |deep: usize| format!("{}a{}", open.repeat(deep), close.repeat(deep));
        assert!(starmath(&nested(30)).is_ok(), "{open}");
        for deep in [70, 1000] {
            refuses(&nested(deep), Refusal::Other);
        }
    }
    assert!(starmath(&"(".repeat(3000)).is_ok(), "alone, none is inside");
}

/// A formula for every command of the tables.
pub(crate) fn samples() -> Vec<String> {
    let words = WORDS.iter().map(|(name, _, kind)| match kind {
        Binary | Sign => format!("a {name} b"),
        _ => format!("{name} x"),
    });
    let greek = GREEK.iter().map(|name| format!("\\{name}"));
    let accents = ACCENTS.iter().map(|(name, _)| format!("{name}{{x}}"));
    let pairs = PAIRS
        .iter()
        .flat_map(|(open, close, ..)| [format!("{open} x {close}"), format!("{open} x")]);
    let environments = ENVIRONMENTS
        .iter()
        .map(|name| format!("\\begin{{{name}}}a&b\\\\c&d\\end{{{name}}}"));
    let shapes = SHAPES.iter().filter_map(|name| {
        Some(match *name {
            "\\frac" | "\\dfrac" | "\\tfrac" | "\\binom" => format!("{name}{{a}}{{b}}"),
            "\\sqrt" => "\\sqrt{x}\\sqrt[3]{x}".into(),
            "\\overline" | "\\underline" | "\\text" | "\\operatorname" | "\\mathrm"
            | "\\mathbf" | "\\mathit" => format!("{name}{{xy}}"),
            "\\mathbb" => "\\mathbb{N}\\mathbb{Z}\\mathbb{Q}\\mathbb{R}\\mathbb{C}".into(),
            "\\left" => "\\left( a \\middle| b \\right]".into(),
            "\\limits" | "\\nolimits" => format!("\\sum{name}_a^b x"),
            "\\displaystyle" => "\\displaystyle x".into(),
            "\\right" | "\\middle" | "\\begin" | "\\end" | "\\\\" => return None,
            gap => format!("a{gap} b"),
        })
    });
    words
        .chain(greek)
        .chain(accents)
        .chain(pairs)
        .chain(environments)
        .chain(shapes)
        .collect()
}

#[test]
fn every_command_of_the_tables_translates() {
    for latex in samples() {
        assert!(starmath(&latex).is_ok(), "{latex}: {:?}", starmath(&latex));
    }
}

/// The help names just the commands of the tables.
#[test]
fn the_help_lists_the_tables() {
    let help = include_str!("../../../../docs/help.md");
    let (_, section) = help.split_once("## ElyDoc 的公式").expect("the section");
    let (section, _) = section.split_once("\n## ").expect("its end");
    let greek = GREEK.iter().map(|name| format!("\\{name}"));
    let told: Vec<String> = (WORDS.iter().map(|(name, ..)| *name))
        .filter(|name| name.starts_with('\\'))
        .chain(ACCENTS.iter().map(|(name, _)| *name))
        .chain(PAIRS.iter().flat_map(|(open, close, ..)| [*open, *close]))
        .chain(SHAPES.iter().copied())
        .chain(ENVIRONMENTS.iter().copied())
        .map(String::from)
        .chain(greek)
        .collect();
    for name in &told {
        assert!(section.contains(&format!("`{name}`")), "{name} is not told");
    }
    for name in section.split('`').skip(1).step_by(2) {
        let refused = ["\\def", "\\newcommand"].contains(&name);
        let command = name.starts_with('\\') && !refused;
        assert!(!command || told.iter().any(|t| t == name), "{name}");
    }
}
