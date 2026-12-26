//! LaTeX to StarMath, for the formula box (#271).

use ratex_lexer::{Lexer, token::Token};
use ratex_parser::{ParseNode, parser::Parser};

/// The steps the kernel's formula parser goes down at most.
const STEPS: usize = 1500;
/// The most of them a group and a sign take.
const GROUP: usize = 24;
const SIGN: usize = 3;
/// More than it takes: a saved DOCX nests these deepest.
const PREFIX: usize = 12;

/// Why a formula has no StarMath.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// A command outside the tables, as the user wrote it.
    Command(String),
    Environment(String),
    Sign(char),
    /// Not LaTeX, from this character on, counted from 1.
    Invalid(Option<usize>),
    /// Nothing that shows.
    Empty,
    Other,
}

/// How a word sits among its neighbours in StarMath.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Term,
    /// Wants a term on both sides.
    Binary,
    /// Plus and minus: only the right side is a must.
    Sign,
    /// Takes the term after it.
    Prefix,
}
use Kind::{Binary, Prefix, Sign, Term};

const WORDS: &[(&str, &str, Kind)] = &[
    ("+", "+", Sign),
    ("-", "-", Sign),
    ("\\pm", "plusminus", Sign),
    ("\\mp", "minusplus", Sign),
    ("*", "*", Binary),
    ("/", "/", Binary),
    ("\\times", "times", Binary),
    ("\\cdot", "cdot", Binary),
    ("\\div", "div", Binary),
    ("\\ast", "*", Binary),
    ("\\oplus", "oplus", Binary),
    ("\\ominus", "ominus", Binary),
    ("\\otimes", "otimes", Binary),
    ("\\odot", "odot", Binary),
    ("\\cup", "union", Binary),
    ("\\cap", "intersection", Binary),
    ("\\setminus", "setminus", Binary),
    ("\\land", "and", Binary),
    ("\\wedge", "and", Binary),
    ("\\lor", "or", Binary),
    ("\\vee", "or", Binary),
    ("=", "=", Binary),
    ("<", "<", Binary),
    (">", ">", Binary),
    ("\\lt", "<", Binary),
    ("\\gt", ">", Binary),
    ("\\ne", "<>", Binary),
    ("\\neq", "<>", Binary),
    ("\\le", "<=", Binary),
    ("\\leq", "<=", Binary),
    ("\\ge", ">=", Binary),
    ("\\geq", ">=", Binary),
    ("\\ll", "<<", Binary),
    ("\\gg", ">>", Binary),
    ("\\approx", "approx", Binary),
    ("\\equiv", "equiv", Binary),
    ("\\sim", "sim", Binary),
    ("\\simeq", "simeq", Binary),
    ("\\propto", "prop", Binary),
    ("\\in", "in", Binary),
    ("\\notin", "notin", Binary),
    ("\\ni", "ni", Binary),
    ("\\subset", "subset", Binary),
    ("\\subseteq", "subseteq", Binary),
    ("\\supset", "supset", Binary),
    ("\\supseteq", "supseteq", Binary),
    ("\\mid", "divides", Binary),
    ("\\parallel", "parallel", Binary),
    ("\\perp", "ortho", Binary),
    ("\\neg", "neg", Prefix),
    ("\\sum", "sum", Prefix),
    ("\\prod", "prod", Prefix),
    ("\\coprod", "coprod", Prefix),
    ("\\int", "int", Prefix),
    ("\\iint", "iint", Prefix),
    ("\\iiint", "iiint", Prefix),
    ("\\oint", "lint", Prefix),
    ("\\lim", "lim", Prefix),
    ("\\to", "rightarrow", Term),
    ("\\rightarrow", "rightarrow", Term),
    ("\\leftarrow", "leftarrow", Term),
    ("\\uparrow", "uparrow", Term),
    ("\\downarrow", "downarrow", Term),
    ("\\Rightarrow", "drarrow", Term),
    ("\\implies", "drarrow", Term),
    ("\\Leftarrow", "dlarrow", Term),
    ("\\Leftrightarrow", "dlrarrow", Term),
    ("\\iff", "dlrarrow", Term),
    ("\\ldots", "dotslow", Term),
    ("\\dots", "dotslow", Term),
    ("\\cdots", "dotsaxis", Term),
    ("\\vdots", "dotsvert", Term),
    ("\\ddots", "dotsdown", Term),
    ("\\forall", "forall", Term),
    ("\\exists", "exists", Term),
    ("\\nabla", "nabla", Term),
    ("\\partial", "partial", Term),
    ("\\infty", "infinity", Term),
    ("\\emptyset", "emptyset", Term),
    ("\\hbar", "hbar", Term),
    ("\\Re", "re", Term),
    ("\\Im", "im", Term),
    ("\\aleph", "aleph", Term),
    ("\\circ", "circ", Term),
    ("|", "\\lline", Term),
    ("\\|", "\\ldline", Term),
    ("\\prime", "\"′\"", Term),
    ("\\#", "\"#\"", Term),
    ("\\%", "\"%\"", Term),
    ("\\&", "\"&\"", Term),
    ("\\_", "\"_\"", Term),
    ("\\$", "\"$\"", Term),
    ("\\sin", "sin", Term),
    ("\\cos", "cos", Term),
    ("\\tan", "tan", Term),
    ("\\cot", "cot", Term),
    ("\\sinh", "sinh", Term),
    ("\\cosh", "cosh", Term),
    ("\\tanh", "tanh", Term),
    ("\\coth", "coth", Term),
    ("\\arcsin", "arcsin", Term),
    ("\\arccos", "arccos", Term),
    ("\\arctan", "arctan", Term),
    ("\\ln", "ln", Term),
    ("\\log", "log", Term),
    ("\\exp", "exp", Term),
    ("\\sec", "\"sec\"", Term),
    ("\\csc", "\"csc\"", Term),
    ("\\lg", "\"lg\"", Term),
    ("\\arg", "\"arg\"", Term),
    ("\\deg", "\"deg\"", Term),
    ("\\dim", "\"dim\"", Term),
    ("\\ker", "\"ker\"", Term),
    ("\\det", "\"det\"", Term),
    ("\\gcd", "\"gcd\"", Term),
    ("\\max", "\"max\"", Term),
    ("\\min", "\"min\"", Term),
    ("\\sup", "\"sup\"", Term),
    ("\\inf", "\"inf\"", Term),
];

/// Greek letters; StarMath writes the capitals in capitals.
const GREEK: &[&str] = &[
    "alpha",
    "beta",
    "gamma",
    "delta",
    "epsilon",
    "zeta",
    "eta",
    "theta",
    "iota",
    "kappa",
    "lambda",
    "mu",
    "nu",
    "xi",
    "pi",
    "rho",
    "sigma",
    "tau",
    "upsilon",
    "phi",
    "chi",
    "psi",
    "omega",
    "varepsilon",
    "vartheta",
    "varpi",
    "varrho",
    "varsigma",
    "varphi",
    "Gamma",
    "Delta",
    "Theta",
    "Lambda",
    "Xi",
    "Pi",
    "Sigma",
    "Upsilon",
    "Phi",
    "Psi",
    "Omega",
];

const ACCENTS: &[(&str, &str)] = &[
    ("\\hat", "hat"),
    ("\\widehat", "widehat"),
    ("\\tilde", "tilde"),
    ("\\widetilde", "widetilde"),
    ("\\bar", "bar"),
    ("\\vec", "vec"),
    ("\\overrightarrow", "widevec"),
    ("\\dot", "dot"),
    ("\\ddot", "ddot"),
    ("\\check", "check"),
    ("\\breve", "breve"),
    ("\\acute", "acute"),
    ("\\grave", "grave"),
];

/// Brackets that pair up: opening, closing, and both in StarMath.
const PAIRS: &[(&str, &str, &str, &str)] = &[
    ("(", ")", "(", ")"),
    ("[", "]", "[", "]"),
    ("\\{", "\\}", "lbrace", "rbrace"),
    ("\\langle", "\\rangle", "langle", "rangle"),
    ("\\lfloor", "\\rfloor", "lfloor", "rfloor"),
    ("\\lceil", "\\rceil", "lceil", "rceil"),
];

/// The commands that shape rather than show.
const SHAPES: &[&str] = &[
    "\\frac",
    "\\dfrac",
    "\\tfrac",
    "\\binom",
    "\\sqrt",
    "\\overline",
    "\\underline",
    "\\text",
    "\\operatorname",
    "\\mathrm",
    "\\mathbf",
    "\\mathit",
    "\\mathbb",
    "\\left",
    "\\right",
    "\\middle",
    "\\limits",
    "\\nolimits",
    "\\displaystyle",
    "\\begin",
    "\\end",
    "\\\\",
    "\\,",
    "\\:",
    "\\;",
    "\\!",
    "\\ ",
    "\\quad",
    "\\qquad",
];

const ENVIRONMENTS: &[&str] = &["matrix", "pmatrix", "bmatrix", "vmatrix", "Vmatrix"];

/// What the parser makes of some commands, and the command.
const EXPANDED: &[(&str, &str)] = &[
    ("≠", "\\ne"),
    ("∉", "\\notin"),
    ("\\@cdots", "\\cdots"),
    ("\\varvdots", "\\vdots"),
    ("\\Longrightarrow", "\\implies"),
    ("\\Longleftrightarrow", "\\iff"),
];

/// `latex` in StarMath.
pub fn starmath(latex: &str) -> Result<String, Refusal> {
    let tokens = Lexer::new(latex).lex_all();
    known(&tokens)?;
    let inner = undelimited(latex);
    let nodes = Parser::new(inner).parse().map_err(|why| {
        // Well written, only nested past the parser's 32.
        if why.message.contains("Recursion limit") {
            return Refusal::Other;
        }
        let skipped = latex.find(inner).unwrap_or(0);
        let at = why.loc.and_then(|loc| latex.get(..skipped + loc.start));
        Refusal::Invalid(at.map(|before| before.chars().count() + 1))
    })?;
    let chained: usize = tokens
        .iter()
        .map(|token| match listed(token.text.as_str()) {
            Some((_, Binary | Sign)) => SIGN,
            Some((_, Prefix)) => PREFIX,
            _ => 0,
        })
        .sum();
    let room = STEPS.saturating_sub(chained) / GROUP;
    match line(&nodes, room)? {
        nothing if nothing.is_empty() => Err(Refusal::Empty),
        star => Ok(star),
    }
}

/// The text within its pair of dollar signs, if any.
fn undelimited(latex: &str) -> &str {
    let text = latex.trim();
    ["$$", "$"]
        .iter()
        .find_map(|mark| text.strip_prefix(mark)?.strip_suffix(mark))
        .unwrap_or(text)
}

/// Refuses the first command or environment outside the tables.
fn known(tokens: &[Token]) -> Result<(), Refusal> {
    for (at, token) in tokens.iter().enumerate() {
        let name = token.text.as_str();
        if name == "\\begin" || name == "\\end" {
            let named: String = tokens[at + 1..]
                .iter()
                .map(|token| token.text.as_str())
                .skip_while(|text| text.trim().is_empty() || *text == "{")
                .take_while(|text| *text != "}" && !text.starts_with('\\'))
                .collect();
            if !named.is_empty() && !ENVIRONMENTS.contains(&named.as_str()) {
                return Err(Refusal::Environment(named));
            }
        }
        if name.len() > 1 && name.starts_with('\\') && !has(name) {
            return Err(Refusal::Command(name.to_string()));
        }
    }
    Ok(())
}

/// True for a command the tables carry.
fn has(name: &str) -> bool {
    listed(name).is_some()
        || SHAPES.contains(&name)
        || ACCENTS.iter().any(|(accent, _)| *accent == name)
        || PAIRS
            .iter()
            .any(|(open, close, ..)| *open == name || *close == name)
}

/// A sign or a command, by the parser's text.
fn word(text: &str) -> Option<(String, Kind)> {
    let text = EXPANDED
        .iter()
        .find(|(made, _)| *made == text)
        .map_or(text, |(_, command)| command);
    listed(text)
}

/// The same, by the name the user writes.
fn listed(text: &str) -> Option<(String, Kind)> {
    if let Some((_, star, kind)) = WORDS.iter().find(|(name, ..)| *name == text) {
        return Some((star.to_string(), *kind));
    }
    let name = text.strip_prefix('\\')?;
    GREEK.contains(&name).then(|| {
        let capital = name.starts_with(|first: char| first.is_uppercase());
        let name = if capital {
            name.to_uppercase()
        } else {
            name.to_string()
        };
        (format!("%{name}"), Term)
    })
}

/// `nodes` as one StarMath expression, no operand missing.
fn line(nodes: &[ParseNode], room: usize) -> Result<String, Refusal> {
    Ok(joined(items(nodes, room)?))
}

fn joined(items: Vec<(String, Kind)>) -> String {
    let mut words: Vec<String> = Vec::new();
    let (mut term, mut wanted) = (false, false);
    for (text, kind) in items {
        if kind == Binary && !term {
            words.push("{}".into());
        }
        words.push(text);
        term = kind == Term;
        wanted = !term;
    }
    if wanted {
        words.push("{}".into());
    }
    words.join(" ")
}

/// The words of `nodes`, nested `room` groups at most.
fn items(nodes: &[ParseNode], room: usize) -> Result<Vec<(String, Kind)>, Refusal> {
    if room == 0 {
        return Err(Refusal::Other);
    }
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(node) = nodes.get(at) {
        let rest = &nodes[at..];
        if let Some((text, used)) = number(rest, room)? {
            out.push((text, Term));
            at += used;
        } else if let Some((text, used)) = bracketed(rest, room)? {
            out.push((text, Term));
            at += used;
        } else if let ParseNode::Styling { body, .. } = node {
            out.extend(items(body, room - 1)?);
            at += 1;
        } else {
            out.extend(item(node, room)?);
            at += 1;
        }
    }
    Ok(out)
}

/// The text of a sign, letter or bracket.
fn sign(node: &ParseNode) -> Option<&str> {
    match node {
        ParseNode::Atom { text, .. }
        | ParseNode::MathOrd { text, .. }
        | ParseNode::TextOrd { text, .. } => Some(text),
        _ => None,
    }
}

/// The same, its scripts aside.
fn bare(node: &ParseNode) -> Option<&str> {
    match node {
        ParseNode::SupSub { base, .. } => base.as_deref().and_then(sign),
        other => sign(other),
    }
}

/// The scripts of a node in StarMath.
fn scripted(node: &ParseNode, room: usize) -> Result<String, Refusal> {
    match node {
        ParseNode::SupSub { sup, sub, .. } => scripts(["_", "^"], [sub, sup], room),
        _ => Ok(String::new()),
    }
}

fn scripts(
    marks: [&str; 2],
    nodes: [&Option<Box<ParseNode>>; 2],
    room: usize,
) -> Result<String, Refusal> {
    let mut out = String::new();
    for (mark, node) in marks.into_iter().zip(nodes) {
        if let Some(node) = node {
            out += &format!(" {mark} {}", group(node, room)?);
        }
    }
    Ok(out)
}

fn digit(node: Option<&ParseNode>) -> Option<&str> {
    node.and_then(sign)
        .filter(|text| text.len() == 1 && text.as_bytes()[0].is_ascii_digit())
}

/// Digits in a row, with the last one's scripts.
fn number(nodes: &[ParseNode], room: usize) -> Result<Option<(String, usize)>, Refusal> {
    let mut text = String::new();
    let mut used = 0;
    while let Some(node) = nodes.get(used) {
        if let Some(figure) = digit(Some(node)) {
            text += figure;
        } else if sign(node) == Some(".") && used > 0 && !text.contains('.') {
            let next = nodes.get(used + 1);
            let next = match next {
                Some(ParseNode::SupSub { base, .. }) => base.as_deref(),
                other => other,
            };
            if digit(next).is_none() {
                break;
            }
            text.push('.');
        } else {
            break;
        }
        used += 1;
    }
    if used == 0 {
        return Ok(None);
    }
    if let Some(node @ ParseNode::SupSub { base, .. }) = nodes.get(used)
        && let Some(figure) = digit(base.as_deref())
    {
        let scripts = scripted(node, room)?;
        return Ok(Some((format!("{text}{figure}{scripts}"), used + 1)));
    }
    Ok(Some((text, used)))
}

/// A bracket with its partner and all between, or alone.
fn bracketed(nodes: &[ParseNode], room: usize) -> Result<Option<(String, usize)>, Refusal> {
    let Some(text) = bare(&nodes[0]) else {
        return Ok(None);
    };
    let Some((open, close, left, right)) = PAIRS
        .iter()
        .find(|(open, close, ..)| *open == text || *close == text)
    else {
        return Ok(None);
    };
    if text == *open && sign(&nodes[0]).is_some() {
        let mut within = 0;
        for (at, node) in nodes.iter().enumerate() {
            match bare(node) {
                Some(text) if text == *open => within += 1,
                Some(text) if text == *close => within -= 1,
                _ => continue,
            }
            if within == 0 {
                let inside = line(&nodes[1..at], room - 1)?;
                let scripts = scripted(node, room)?;
                return Ok(Some((format!("{left} {inside} {right}{scripts}"), at + 1)));
            }
        }
    }
    let alone = if text == *open { left } else { right };
    let scripts = scripted(&nodes[0], room)?;
    Ok(Some((format!("\\{alone}{scripts}"), 1)))
}

/// `node` in braces, whatever it holds.
fn group(node: &ParseNode, room: usize) -> Result<String, Refusal> {
    Ok(braced(match node {
        ParseNode::OrdGroup { body, .. } => line(body, room - 1)?,
        other => line(std::slice::from_ref(other), room - 1)?,
    }))
}

fn braced(inside: String) -> String {
    format!("{{{inside}}}")
}

fn item(node: &ParseNode, room: usize) -> Result<Vec<(String, Kind)>, Refusal> {
    let term = |text: String| Ok(vec![(text, Term)]);
    match node {
        ParseNode::Atom { text, .. }
        | ParseNode::MathOrd { text, .. }
        | ParseNode::TextOrd { text, .. } => Ok(vec![shown(text)?]),
        ParseNode::Op {
            name: Some(name), ..
        } => Ok(vec![shown(name)?]),
        ParseNode::HtmlMathMl { mathml, .. } => {
            let text = innermost(mathml).ok_or(Refusal::Other)?;
            Ok(vec![word(text).ok_or(Refusal::Other)?])
        }
        ParseNode::OrdGroup { body, .. } => match innermost(body) {
            Some("\\varvdots") => Ok(vec![shown("\\varvdots")?]),
            _ => term(group(node, room)?),
        },
        ParseNode::SupSub { base, sup, sub, .. } => {
            Ok(vec![with_scripts(base.as_deref(), sub, sup, room)?])
        }
        ParseNode::GenFrac {
            numer,
            denom,
            has_bar_line,
            ..
        } => {
            let (above, below) = (group(numer, room)?, group(denom, room)?);
            term(if *has_bar_line {
                format!("{{{above} over {below}}}")
            } else {
                format!("left ( binom {above} {below} right )")
            })
        }
        ParseNode::Sqrt { body, index, .. } => {
            let body = group(body, room)?;
            term(match index {
                Some(index) => format!("{{nroot {} {body}}}", group(index, room)?),
                None => format!("{{sqrt {body}}}"),
            })
        }
        ParseNode::Accent { label, base, .. } => {
            let (_, accent) = ACCENTS
                .iter()
                .find(|(name, _)| name == label)
                .ok_or(Refusal::Other)?;
            term(format!("{{{accent} {}}}", group(base, room)?))
        }
        ParseNode::Overline { body, .. } => term(format!("{{overline {}}}", group(body, room)?)),
        ParseNode::Underline { body, .. } => term(format!("{{underline {}}}", group(body, room)?)),
        ParseNode::Text { body, .. } | ParseNode::OperatorName { body, .. } => {
            term(format!("\"{}\"", words(body)?))
        }
        ParseNode::Font { font, body, .. } => term(in_font(font, body, room)?),
        ParseNode::SpacingNode { .. } => term("~".into()),
        ParseNode::Kern { dimension, .. } => Ok(space(dimension.number, &dimension.unit)),
        ParseNode::LeftRight {
            body, left, right, ..
        } => {
            let (left, right) = (delimiter(left, true)?, delimiter(right, false)?);
            let parts = body
                .split(|node| matches!(node, ParseNode::Middle { .. }))
                .map(|part| line(part, room - 1))
                .collect::<Result<Vec<_>, _>>()?;
            for node in body {
                if let ParseNode::Middle { delim, .. } = node
                    && delim != "|"
                {
                    return Err(Refusal::Command("\\middle".into()));
                }
            }
            let inside = parts.join(" mline ");
            term(format!("left {left} {inside} right {right}"))
        }
        ParseNode::Array { body, .. } => term(matrix(body, room)?),
        _ => Err(Refusal::Other),
    }
}

/// A sign as StarMath's word, letter or text.
fn shown(text: &str) -> Result<(String, Kind), Refusal> {
    if let Some(word) = word(text) {
        return Ok(word);
    }
    let mut signs = text.chars();
    match (signs.next(), signs.next()) {
        (Some('"' | '\\'), None) => Err(Refusal::Sign(text.chars().next().unwrap_or('"'))),
        (Some(one), None) if one.is_alphabetic() => Ok((one.to_string(), Term)),
        (Some(one), None) if !one.is_control() => Ok((format!("\"{one}\""), Term)),
        _ => Err(Refusal::Other),
    }
}

/// The first sign inside `nodes`, through what wraps it.
fn innermost(nodes: &[ParseNode]) -> Option<&str> {
    match nodes.first()? {
        ParseNode::MClass { body, .. } => innermost(body),
        node => sign(node),
    }
}

fn with_scripts(
    base: Option<&ParseNode>,
    sub: &Option<Box<ParseNode>>,
    sup: &Option<Box<ParseNode>>,
    room: usize,
) -> Result<(String, Kind), Refusal> {
    let limits = match base {
        Some(ParseNode::Op { limits, .. } | ParseNode::OperatorName { limits, .. }) => *limits,
        _ => false,
    };
    let (text, kind) = match base {
        None => ("{}".to_string(), Term),
        Some(base) => {
            let mut one = items(std::slice::from_ref(base), room - 1)?;
            match one.len() {
                1 => one.remove(0),
                _ => (braced(joined(one)), Term),
            }
        }
    };
    // Word gets no others; `to` takes in a minus.
    let marks = if limits || kind == Prefix {
        ["csub", "csup"]
    } else {
        ["_", "^"]
    };
    // A scripted plus or minus signs no operand.
    let kind = if kind == Sign { Binary } else { kind };
    Ok((text + &scripts(marks, [sub, sup], room)?, kind))
}

/// The letters of a `\text` or an operator's name.
fn words(body: &[ParseNode]) -> Result<String, Refusal> {
    let mut out = String::new();
    for node in body {
        let text = match node {
            ParseNode::SpacingNode { .. } => " ",
            ParseNode::Kern { .. } => " ",
            node => sign(node).ok_or(Refusal::Other)?,
        };
        let text = match text.strip_prefix('\\') {
            Some(escaped) if escaped.chars().count() == 1 => escaped,
            _ => text,
        };
        match text.chars().next() {
            Some('"') => return Err(Refusal::Sign('"')),
            _ if text.chars().count() != 1 => return Err(Refusal::Other),
            _ => out += text,
        }
    }
    Ok(out)
}

fn in_font(font: &str, body: &ParseNode, room: usize) -> Result<String, Refusal> {
    let nodes = match body {
        ParseNode::OrdGroup { body, .. } => body.as_slice(),
        other => std::slice::from_ref(other),
    };
    let plain = nodes
        .iter()
        .map(|node| sign(node).filter(|text| text.chars().all(char::is_alphanumeric)))
        .collect::<Option<String>>();
    Ok(match (font, plain.as_deref()) {
        ("mathbb", Some(set @ ("N" | "Z" | "Q" | "R" | "C"))) => format!("set{set}"),
        ("mathbb", _) => return Err(Refusal::Command("\\mathbb".into())),
        ("mathrm", Some(plain)) if !plain.is_empty() => format!("\"{plain}\""),
        ("mathrm", _) => format!("{{nitalic {}}}", group(body, room)?),
        ("mathbf", _) => format!("{{bold nitalic {}}}", group(body, room)?),
        ("mathit", _) => format!("{{ital {}}}", group(body, room)?),
        _ => return Err(Refusal::Other),
    })
}

/// A gap in StarMath's two widths; none if negative.
fn space(number: f64, unit: &str) -> Vec<(String, Kind)> {
    let text = match unit {
        "em" if number > 0.0 => "~ ~ ".repeat(number.min(4.0).ceil() as usize),
        "mu" if number >= 4.0 => "~".into(),
        "mu" if number > 0.0 => "`".into(),
        _ => return Vec::new(),
    };
    vec![(text.trim_end().to_string(), Term)]
}

fn delimiter(text: &str, left: bool) -> Result<&'static str, Refusal> {
    let pair = PAIRS
        .iter()
        .find_map(|(open, close, first, second)| match text {
            _ if text == *open => Some(*first),
            _ if text == *close => Some(*second),
            _ => None,
        });
    match (pair, text, left) {
        (Some(star), ..) => Ok(star),
        (_, ".", _) => Ok("none"),
        (_, "|" | "\\vert", true) => Ok("lline"),
        (_, "|" | "\\vert", false) => Ok("rline"),
        (_, "\\|" | "\\Vert", true) => Ok("ldline"),
        (_, "\\|" | "\\Vert", false) => Ok("rdline"),
        _ => Err(text.chars().next().map_or(Refusal::Other, Refusal::Sign)),
    }
}

/// Rows of cells, the short rows filled up.
fn matrix(rows: &[Vec<ParseNode>], room: usize) -> Result<String, Refusal> {
    let across = rows.iter().map(Vec::len).max().unwrap_or(0);
    if across == 0 {
        return Err(Refusal::Other);
    }
    let rows = rows
        .iter()
        .map(|row| {
            let mut cells = row
                .iter()
                .map(|cell| group(cell, room))
                .collect::<Result<Vec<_>, _>>()?;
            cells.resize(across, "{}".into());
            Ok(cells.join(" # "))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(format!("{{matrix {{{}}}}}", rows.join(" ## ")))
}

#[cfg(test)]
mod tests;
