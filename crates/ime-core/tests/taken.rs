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

    // A reset (a click in the field) drops the held letters: the shell
    // delivers a commit sent now to wherever the click put the focus
    // (D-FB-2).
    app.type_str(&mut ime, id, "as");
    let reset = ime.reset(id);
    assert!(
        !reset
            .iter()
            .any(|action| matches!(action, Action::Commit(_)))
    );
    app.apply_actions(&reset);
    assert_eq!(app.text, "media được ");
    assert_eq!(ime.buffered_len(id), 0);
    app.type_str(&mut ime, id, "vieejt ");
    assert_eq!(
        app.text, "media được việt ",
        "the field still holds its words"
    );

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
fn a_word_held_in_the_field_is_dropped_on_focus_out() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "v");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "ieejt");
    // GNOME Shell would put a commit answering its FocusOut into the next
    // field: only what the field took stays (D-FB-2).
    let out = ime.focus_out(id);
    assert!(!out.iter().any(|action| matches!(action, Action::Commit(_))));
    app.apply_actions(&out);
    assert_eq!(app.text, "v");
    assert_eq!(ime.buffered_len(id), 0);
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

#[test]
fn the_held_letters_go_to_the_field_after_a_pause() {
    // "Type media, pause, click the search button": the word is in the field
    // before the focus can move (D-FB-2).
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "edia");
    assert!(ime.holding(id));
    assert_eq!(ime.commit_held(id), [Action::Commit("edia".into())]);
    app.text.push_str("edia");
    assert!(!ime.holding(id), "everything typed is in the field");
    assert_eq!(ime.commit_held(id), [], "nothing twice");
    // A focus change now loses nothing.
    let out = ime.focus_out(id);
    app.apply_actions(&out);
    assert_eq!(app.text, "media");
}

#[test]
fn a_word_goes_on_after_a_pause() {
    for (before, shown, after, expected) in [
        // More letters: only they follow.
        ("vieej", "việ", "t ", "việt "),
        ("medi", "medi", "a ", "media "),
        // Telex over letters already in the field: the whole word follows
        // them, as over taken letters (accepted cost of D-FB-2).
        ("vie", "vie", "ejt ", "vieviệt "),
        // BackSpace over letters in the field deletes there.
        ("med", "med", "<<<a ", "a "),
    ] {
        let mut ime = ime();
        let id = ctx(&mut ime, PREEDIT);
        let mut app = App::default();
        app.type_str(&mut ime, id, &before[..1]);
        take_preedit(&mut app, &mut ime, id);
        app.type_str(&mut ime, id, &before[1..]);
        let held = ime.commit_held(id);
        app.apply_actions(&held);
        assert_eq!(app.text, shown, "{before}");
        app.type_str(&mut ime, id, after);
        assert_eq!(app.text, expected, "{before} pause {after}");
    }
}

#[test]
fn only_a_field_that_took_the_preedit_holds_for_a_pause() {
    let mut ime = ime();
    let plain = ctx(&mut ime, PREEDIT);
    App::default().type_str(&mut ime, plain, "vie");
    assert!(!ime.holding(plain));
    assert_eq!(ime.commit_held(plain), []);
    // A client without preedit keeps its word to its end (AC-3).
    let hold = ctx(&mut ime, HOLD);
    App::default().type_str(&mut ime, hold, "vie");
    assert!(!ime.holding(hold));
    assert_eq!(ime.commit_held(hold), []);
    assert_eq!(ime.focus_out(hold), [Action::Commit("vie".into())]);
}

#[test]
fn ctrl_shift_keeps_the_field_holding() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "edia ");
    for result in tap_ctrl_shift(&mut ime, id) {
        app.apply_actions(&result.actions);
    }
    assert_eq!(ime.mode(), ime_core::Mode::En);
    app.type_str(&mut ime, id, "vieejt ");
    for result in tap_ctrl_shift(&mut ime, id) {
        app.apply_actions(&result.actions);
    }
    assert_eq!(ime.mode(), ime_core::Mode::Vi);
    // Back in Vietnamese the field still holds: no preedit, no `dđ`.
    for result in app.type_str(&mut ime, id, "dduowcj") {
        assert_eq!(result.actions, []);
    }
    app.type_str(&mut ime, id, " ");
    assert_eq!(app.text, "media vieejt được ");
}

#[test]
fn a_field_that_shows_its_preedit_as_its_text_gets_it_back() {
    // Some applications report the preedit as part of their text. When the
    // preedit is taken away there, it leaves their text: the word goes on as
    // a preedit and no letter is lost.
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    assert_eq!(ime.preedit_taken(id, "m"), Some(vec![Action::HidePreedit]));
    app.preedit.clear();
    app.type_str(&mut ime, id, "e");
    let back = ime.preedit_returned(id).expect("the word was taken");
    assert_eq!(
        back,
        [Action::UpdatePreedit {
            text: "me".into(),
            cursor: 2
        }]
    );
    app.apply_actions(&back);
    // Not taken again in this focus, and the word ends as usual.
    assert_eq!(ime.preedit_taken(id, "me"), None);
    app.type_str(&mut ime, id, "dia ");
    assert_eq!(app.text, "media ");
    assert_eq!(ime.preedit_returned(id), None, "nothing taken");

    // Another focus watches again.
    app.apply_actions(&ime.focus_out(id));
    ime.focus_in(id);
    app.type_str(&mut ime, id, "v");
    assert!(ime.preedit_taken(id, "v").is_some());
}

#[test]
fn a_focus_in_without_a_focus_out_drops_the_held_letters() {
    let mut ime = ime();
    let id = ctx(&mut ime, PREEDIT);
    let mut app = App::default();
    app.type_str(&mut ime, id, "m");
    take_preedit(&mut app, &mut ime, id);
    app.type_str(&mut ime, id, "edia");
    ime.focus_in(id);
    assert!(!ime.holding(id));
    assert_eq!(ime.commit_held(id), []);
    assert_eq!(ime.buffered_len(id), 0);
    assert_eq!(app.text, "m");
    // The new field gets a preedit again.
    let last = app.type_str(&mut ime, id, "vi").pop().expect("a key");
    assert_eq!(
        last.actions,
        [Action::UpdatePreedit {
            text: "vi".into(),
            cursor: 2
        }]
    );
}
