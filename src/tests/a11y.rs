//! TESTING §2 test 14 (a11y labels) and the announcements of SPEC §9.

use super::*;
use crate::scenes::{history, reading as scene};
use crate::state::Dialog;
use serde_json::Value;

fn json(rt: &Runtime<Ui>) -> String {
    rt.accessibility_json().to_string()
}

/// Every node of the accessibility tree.
fn nodes(v: &Value, out: &mut Vec<Value>) {
    if let Some(children) = v.get("children").and_then(Value::as_array) {
        for c in children {
            nodes(c, out);
        }
    }
    out.push(v.clone());
}

fn all(rt: &Runtime<Ui>) -> Vec<Value> {
    let mut out = Vec::new();
    let tree: Value = serde_json::from_str(&json(rt)).expect("json");
    nodes(&tree, &mut out);
    out
}

/// Interactive nodes without a name: the failure SPEC §9 forbids.
fn unnamed(rt: &Runtime<Ui>) -> Vec<String> {
    all(rt)
        .iter()
        .filter(|n| {
            matches!(
                n.get("role").and_then(Value::as_str),
                Some("button" | "switch" | "checkbox" | "radio" | "link" | "segment")
            )
        })
        .filter(|n| {
            n.get("name")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
        })
        .map(|n| format!("{n}"))
        .collect()
}

fn on_scene(f: fn(&mut Ui)) -> Runtime<Ui> {
    let mut rt = tall_runtime();
    rt.update(move |ui, _| {
        history::backdrop(ui);
        f(ui);
    });
    advance(&mut rt, 0.6);
    rt
}

#[test]
fn figures_carry_the_spec_labels() {
    let rt = on_scene(scene::two);
    let j = json(&rt);
    assert!(
        j.contains(
            "Hexagram 3, Difficulty at the Beginning, Zhūn. Lines from the bottom: seven; six, changing; eight; six, changing; seven; eight."
        ),
        "primary figure label missing"
    );
    let relating = all(&rt)
        .into_iter()
        .filter_map(|n| n.get("name").and_then(Value::as_str).map(str::to_string))
        .find(|n| n.starts_with("Hexagram 58,"))
        .expect("relating figure label");
    assert!(!relating.contains("changing"), "{relating}");
}

#[test]
fn coins_have_labels_before_and_after_a_toss() {
    let mut rt = runtime();
    assert!(json(&rt).contains("Coin 1:"));
    tap(&mut rt, "cast/toss");
    advance(&mut rt, 2.0);
    let j = json(&rt);
    for n in 1..=3 {
        assert!(j.contains(&format!("Coin {n}: ")), "coin {n}");
    }
}

#[test]
fn history_rows_name_the_reading() {
    let rt = on_scene(scene::two);
    assert!(
        json(&rt).contains(
            "Should I take the new job?. Hexagram 3, Difficulty at the Beginning, changing to hexagram 58, The Joyous."
        )
    );
}

#[test]
fn every_icon_button_is_named_on_every_route() {
    for f in [
        (|ui: &mut Ui| ui.route = crate::state::Route::Cast) as fn(&mut Ui),
        scene::two,
        history::library,
        history::library_matrix,
        history::hexagram_3,
        |ui| ui.dialog = Some(Dialog::Settings),
        |ui| ui.dialog = Some(Dialog::About),
    ] {
        let rt = on_scene(f);
        assert_eq!(unnamed(&rt), Vec::<String>::new());
    }
}

#[test]
fn toss_results_are_announced() {
    let mut rt = runtime();
    tap(&mut rt, "cast/toss");
    advance(&mut rt, 2.0);
    let expected = {
        let t = rt.state.cast.partial.tosses()[0];
        crate::copy::chip_text(&t, iching::CastMethod::ThreeCoins)
    };
    let announced = rt.state.last_announced.clone();
    assert_eq!(announced.as_deref(), Some(expected.as_str()));
}
