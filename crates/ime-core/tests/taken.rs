//! A field that takes the shown preedit into its text by itself (D-FB-1):
//! Chrome does it when a page rewrites the field's value on every input event.

mod common;

use common::*;
use ime_core::{Action, CtxId, Ime, keysym};

/// The client turns the shown preedit into text, as Chrome does; the engine
/// is told what it took.
fn take_preedit(app: &mut App, ime: &mut Ime, id: CtxId) -> Vec<Action> {
    let taken = std::mem::take(&mut app.preedit);
    app.text.push_str(&taken);
    let actions = ime
        .preedit_taken(id, &taken)
        .expect("the start of the word was taken");
    app.apply_actions(&actions);
    actions
}

#[test]
fn the_taken_preedit_is_not_committed_again() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    assert_eq!(take_preedit(&mut app, &mut ime, id), [Action::HidePreedit]);

    // The rest of the word is held, nothing is shown until it ends.
    for result in app.type_str(&mut ime, id, "edia") {
        assert!(result.handled);
        assert_eq!(result.actions, []);
    }
    assert_eq!((app.text.as_str(), app.preedit.as_str()), ("m", ""));
    app.type_str(&mut ime, id, " ");
    assert_eq!(app.text, "media ");
}

#[test]
fn telex_goes_on_over_the_taken_letters() {
    for (keys, taken_after, expected) in [
        ("vieejt ", 1, "việt "),
        ("vieejt ", 2, "việt "),
        ("dduowcj ", 2, "được "),
    ] {
        let mut ime = ime();
        let id = ctx(&mut ime, PREEDIT);
        let mut app = App::default();
        app.type_str(&mut ime, id, &keys[..taken_after]);
        take_preedit(&mut app, &mut ime, id);
        app.type_str(&mut ime, id, &keys[taken_after..]);
        assert_eq!(app.text, expected, "{keys} taken after {taken_after} keys");
    }
}

#[test]
fn a_change_to_the_taken_letters_puts_the_whole_word_after_them() {
    // `dd` makes `đ` of the `d` the field already took: it cannot be taken
    // back, so no letter is lost and the first letter stays (D-FB-1).
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "d");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "duowcj ");
    assert_eq!(app.text, "dđược ");
}

#[test]
fn later_words_in_the_field_are_held_until_the_focus_changes() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "edia ");

    let shown: Vec<_> = app
        .type_str(&mut ime, id, "dduowcj")
        .into_iter()
        .flat_map(|result| result.actions.clone())
        .collect();
    assert_eq!(shown, [], "no preedit in this field any more");
    app.type_str(&mut ime, id, " ");
    assert_eq!(app.text, "media được ");

    // A reset (a click in the field) keeps the field as it is.
    app.type_str(&mut ime, id, "as");
    app.apply_actions(&ime.reset(id));
    assert_eq!(app.text, "media được á");

    // Another field: the preedit is back.
    app.apply_actions(&ime.focus_out(id));
    ime.focus_in(id);
    let last = app.type_str(&mut ime, id, "vieet").pop().expect("a key");
    assert_eq!(
        last.actions,
        [Action::UpdatePreedit {
            text: "viêt".into(),
            cursor: 4
        }]
    );
}

#[test]
fn a_word_held_in_the_field_is_committed_on_focus_out() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "v");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "ieejt");
    app.apply_actions(&ime.focus_out(id));
    assert_eq!(app.text, "việt");
}

#[test]
fn backspace_deletes_as_in_a_field_without_an_input_method() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "me");
    take_preedit(&mut app, &mut ime, id);
    // Held letters go first, then the field deletes its own text.
    let results = app.type_str(&mut ime, id, "d<<<");
    let handled: Vec<bool> = results.iter().map(|result| result.handled).collect();
    assert_eq!(handled, [true, true, false, false]);
    assert_eq!(app.text, "");
    assert_eq!(app.keys, [keysym::BACKSPACE, keysym::BACKSPACE]);
    assert_eq!(ime.buffered_len(id), 0);

    // Typing goes on in the field, held.
    app.type_str(&mut ime, id, "vieejt ");
    assert_eq!(app.text, "việt ");
}

#[test]
fn backspace_inside_a_held_word_takes_its_last_letter() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "edix<a ");
    assert_eq!(app.text, "media ");
}

#[test]
fn text_that_is_not_the_start_of_the_word_changes_nothing() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "me");
    for other in ["", "x", "med", "e"] {
        assert_eq!(ime.preedit_taken(id, other), None, "{other:?}");
    }
    // Nothing is composed: nothing can be taken.
    let idle = ctx(&mut ime, PREEDIT);
    assert_eq!(ime.preedit_taken(idle, "m"), None);
    // Fields without a preedit never take one.
    for caps in [HOLD, SURROUNDING, PASSWORD] {
        let other = ctx(&mut ime, caps);
        App::default().type_str(&mut ime, other, "m");
        assert_eq!(ime.preedit_taken(other, "m"), None);
    }
    app.type_str(&mut ime, id, "dia ");
    assert_eq!(app.text, "media ");
}
