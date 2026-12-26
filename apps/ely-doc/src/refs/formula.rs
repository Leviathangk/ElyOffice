//! The formula box: StarMath, or LaTeX made into it (#271).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    forms::{FormField, Input, InputEvent, TextInput},
    overlays::Dialog as Card,
    theme::ControlSize,
};
use gpui::{
    App, AppContext as _, Context, Entity, Focusable as _, ParentElement as _, SharedString,
    Styled as _, Window, div,
};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;
use crate::latex::{Refusal, starmath};

impl Docs {
    /// Opens the box on `text`, which is StarMath.
    pub(crate) fn ask_formula(
        &mut self,
        edits: bool,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(over) = self.front(cx) else {
            return self.no_document(cx);
        };
        let field = cx.new(|cx| TextInput::new(window, cx));
        field.update(cx, |field, cx| {
            field.set_text(text, cx);
            field.select(0..text.len(), cx);
        });
        let opened = over.opened;
        cx.subscribe(&field, move |docs, _, event: &InputEvent, cx| match event {
            InputEvent::Submit => docs.send_formula(opened, cx),
            InputEvent::Changed => cx.notify(),
            InputEvent::Focus | InputEvent::Blur => {}
        })
        .detach();
        self.dialog = Some(Dialog::Formula {
            edits,
            latex: false,
            field,
            over,
        });
        cx.notify();
    }

    /// Sends box `opened`, unless its text cannot go.
    pub(crate) fn send_formula(&mut self, opened: u64, cx: &mut Context<Self>) {
        let Some(Dialog::Formula {
            latex, field, over, ..
        }) = self.dialog_opened(opened)
        else {
            return log::info!("doc: formula box {opened} is gone");
        };
        let (latex, field, over) = (*latex, field.clone(), over.clone());
        let formula = match written(latex, field.read(cx).text()) {
            Ok(formula) => formula,
            Err((key, _)) => return log::info!("doc: the formula box held back: {key}"),
        };
        if !self.asked_in_front(&over, cx) {
            return;
        }
        self.run_active("formula.insert", &[&formula], cx);
        cx.notify();
    }
}

/// A message's key, with its one argument.
type Why = (&'static str, Option<(&'static str, String)>);

/// The box's text in StarMath, or why not.
pub(super) fn written(latex: bool, text: &str) -> Result<String, Why> {
    let text = text.trim();
    match (latex, text.is_empty()) {
        (false, true) => Err(("doc.formula.empty", None)),
        (true, true) => Err(("doc.formula.latex_empty", None)),
        (false, false) => Ok(text.to_string()),
        (true, false) => starmath(text).map_err(|refusal| match refusal {
            Refusal::Command(name) => ("doc.formula.latex_command", Some(("name", name))),
            Refusal::Environment(name) => ("doc.formula.latex_environment", Some(("name", name))),
            Refusal::Sign(sign) => ("doc.formula.latex_sign", Some(("sign", sign.to_string()))),
            Refusal::Invalid(Some(at)) => {
                ("doc.formula.latex_invalid", Some(("at", at.to_string())))
            }
            Refusal::Invalid(None) => ("doc.formula.latex_unread", None),
            Refusal::Other => ("doc.formula.latex_other", None),
        }),
    }
}

/// The formula box: the syntax, then the formula.
pub fn formula_dialog(
    this: Entity<Docs>,
    (edits, latex, field, over): (bool, bool, &Entity<TextInput>, &Over),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let text = |key: &str| Docs::text(cx, key, &[]);
    let opened = over.opened;
    let (title, submit) = if edits {
        ("doc.formula.edit", "doc.formula.apply")
    } else {
        ("doc.formula.title", "doc.insert.insert")
    };
    let syntax = {
        let this = this.clone();
        SegmentedControl::new(
            "doc-formula-syntax",
            if latex { "latex" } else { "starmath" },
        )
        .size(ControlSize::Sm)
        .segment("starmath", "StarMath", None)
        .segment("latex", "LaTeX", None)
        .on_change(move |value, _, cx| {
            let picked = value.as_ref() == "latex";
            this.update(cx, |docs, cx| {
                if let Some(Dialog::Formula { latex, .. }) = docs.dialog_opened(opened) {
                    *latex = picked;
                }
                cx.notify();
            })
        })
    };
    let typed = field.read(cx).text();
    let why = written(latex, typed).err();
    let held = why.is_some();
    let said: Option<SharedString> = (why.filter(|_| !typed.is_empty())).map(|(key, argument)| {
        let argument = (argument.iter())
            .map(|(name, value)| (*name, value.as_str()))
            .collect::<Vec<_>>();
        Docs::text(cx, key, &argument)
    });
    let mut formula = FormField::new("doc-formula-field", text("doc.formula.text"))
        .child(Input::new(field).invalid(said.is_some()));
    if let Some(said) = said {
        formula = formula.error(said);
    }
    let submit = text(submit);
    Card::new("doc-formula", text(title), dismiss)
        .focus_first(field.read(cx).focus_handle(cx))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    FormField::new("doc-formula-written", text("doc.formula.written"))
                        .child(syntax),
                )
                .child(formula),
        )
        .action(ely_office::cancel(cx))
        .action(move |_| {
            Button::new("doc-formula-go", submit)
                .variant(ButtonVariant::Primary)
                .disabled(held)
                .on_click(move |_, _, cx| {
                    this.update(cx, |docs, cx| docs.send_formula(opened, cx));
                })
        })
}
