//! A gem in the tooltip look: 19 +1 is no 20, what a Vaal Orb can do to it, and its sockets.
use super::*;
use super::tooltip::{click, draw, place, sent, spot, styled_text};
use crate::numbers::{End2, Num, NumberBox};
use gpui::{MouseButton, px};
use serde_json::{Value, json};

fn gem(name: &str) -> String { std::fs::read_to_string(fixtures().join("gems").join(format!("{name}.txt"))).unwrap() }
fn head(n: Num) -> String { format!("tip-head-{}", n as usize) }
/// What the trade site is asked of a gem.
fn misc(o: &Open) -> Value { sent(o)["query"]["filters"]["misc_filters"]["filters"].clone() }
fn press(o: &mut Open, name: &str) { let at = place(o, name).center(); click(o, at, MouseButton::Left) }
fn press_line(o: &mut Open, n: Num) { let b = place(o, &head(n)); click(o, gpui::point(b.left() + px(120.), b.center().y), MouseButton::Left) }
/// The bar's buttons, those that are lit in brackets.
fn bar(o: &Open) -> Vec<String> {
    o.panel.read_with(o.cx, |p, _| { let g = p.gem_tip().unwrap(); g.buttons(p.preset()).into_iter().map(|v| if g.is_on(p.preset(), v) { format!("[{v:?}]") } else { format!("{v:?}") }).collect() })
}
fn wants(o: &Open) -> (Option<f64>, bool) { o.panel.read_with(o.cx, |p, _| { let v = p.preset().filters.gem_vaal; (v.by, v.twice) }) }

/// It opens as 19 +1. The total's line asks for any 20, the two under it for just these again, and no line moves.
#[gpui::test]
fn a_level_from_corruption_is_its_own(cx: &mut TestAppContext) {
    let lines = [Num::GemLevel, Num::OwnLevel, Num::VaalLevel, Num::Quality].map(head).into_iter().chain(["tip-ring-1".into(), "corrupted-line".into()]).collect::<Vec<_>>();
    for (name, total, by) in [("tempest-bell", 20, 1.), ("tempest-bell-lost", 19, -1.)] {
        let mut o = styled_text(Game::Poe2, &gem(name), cx);
        let stand = |o: &mut Open| lines.iter().map(|l| place(o, l)).collect::<Vec<_>>();
        let (was, start) = (stand(&mut o), misc(&o));
        assert_eq!((&start["gem_level"], &start["corrupted"], wants(&o)), (&json!({ "min": total, "max": total }), &json!({ "option": "true" }), (Some(by), false)), "{name}");
        press_line(&mut o, Num::GemLevel);
        assert_eq!((&misc(&o)["gem_level"], &misc(&o)["corrupted"], wants(&o).0), (&json!({ "min": total }), &Value::Null, None), "{name}: any of that level");
        assert_eq!(stand(&mut o), was, "{name}");
        press_line(&mut o, Num::OwnLevel);
        assert_eq!((misc(&o), wants(&o).0), (start, Some(by)), "{name}");
        assert_eq!(stand(&mut o), was, "{name}");
        // Its own levels one down: the total follows.
        o.panel.update(o.cx, |p, cx| p.step(NumberBox::Head(Num::OwnLevel, false), false, cx));
        assert_eq!((&misc(&o)["gem_level"], wants(&o).0), (&json!({ "min": total - 1, "max": total - 1 }), Some(by)), "{name}");
        o.panel.update(o.cx, |p, cx| p.step(NumberBox::Head(Num::VaalLevel, false), true, cx));
        assert_eq!((&misc(&o)["gem_level"], wants(&o).0), (&json!({ "min": total, "max": total }), Some(by + 1.)), "{name}");
    }
}

/// Each result by itself, two of them for a twice corrupted one, and the lit ones pressed again are the gem in hand.
#[gpui::test]
fn vaal_results_go_together(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, &gem("tempest-bell-clean"), cx);
    let start = sent(&o);
    assert_eq!(bar(&o), ["[Clean]", "Level(-1)", "Level(1)", "Quality", "Socket"]);
    press(&mut o, "tip-vaal-2");
    assert_eq!((bar(&o), wants(&o)), (["Clean", "Level(-1)", "[Level(1)]", "Quality", "Socket"].map(String::from).to_vec(), (Some(1.), false)));
    assert_eq!((&misc(&o)["gem_level"], &misc(&o)["corrupted"]), (&json!({ "min": 21, "max": 21 }), &json!({ "option": "true" })));
    press(&mut o, "tip-vaal-3");
    assert_eq!((bar(&o), wants(&o)), (["Clean", "Level(-1)", "[Level(1)]", "Level(2)", "[Quality]", "Socket"].map(String::from).to_vec(), (Some(1.), true)), "two at once are twice corrupted");
    assert_eq!(misc(&o)["quality"], json!({ "min": 21 }));
    // Two levels are both corruptions.
    press(&mut o, "tip-vaal-3");
    assert_eq!((bar(&o)[4].as_str(), wants(&o), &misc(&o)["gem_level"]), ("Quality", (Some(2.), true), &json!({ "min": 22, "max": 22 })));
    press(&mut o, "tip-vaal-4");
    assert_eq!((bar(&o)[2].as_str(), wants(&o)), ("[Level(1)]", (Some(1.), true)));
    press(&mut o, "tip-vaal-4");
    assert_eq!(wants(&o), (Some(1.), false));
    press(&mut o, "tip-vaal-2");
    assert_eq!((sent(&o), wants(&o)), (start.clone(), (None, false)), "the gem in hand again");
    press(&mut o, "tip-vaal-4");
    assert!(sent(&o).to_string().contains(r#""gem_sockets":{"min":3}"#), "{}", sent(&o));
    press(&mut o, "tip-vaal-0");
    assert_eq!(sent(&o), start);
    // The word goes on to twice corrupted by itself.
    for (n, now) in [(1, (Value::Null, false)), (2, (json!({ "option": "true" }), false)), (3, (json!({ "option": "true" }), true)), (4, (json!({ "option": "false" }), false))] {
        press(&mut o, "corrupted");
        assert_eq!((misc(&o)["corrupted"].clone(), wants(&o).1), now, "press {n}");
    }
}

/// PoE 1 has its Vaal form for the sockets, and one number for its level.
#[gpui::test]
fn a_vaal_form_and_a_level(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe1, &gem("spark"), cx);
    let start = sent(&o);
    assert_eq!(bar(&o), ["[Clean]", "Level(-1)", "Level(1)", "Quality", "Form"]);
    assert!(spot(&mut o, &head(Num::OwnLevel)).is_none());
    press(&mut o, "tip-vaal-4");
    assert!(sent(&o).to_string().contains("Vaal Spark"), "{}", sent(&o));
    press(&mut o, "tip-vaal-2");
    assert_eq!((bar(&o), &misc(&o)["gem_level"]), (["Clean", "Level(-1)", "[Level(1)]", "Quality", "[Form]"].map(String::from).to_vec(), &json!({ "min": 21 })));
    press(&mut o, "tip-vaal-1");
    assert_eq!(misc(&o)["gem_level"], json!({ "min": 19, "max": 19 }));
    press(&mut o, "tip-vaal-1");
    press(&mut o, "tip-vaal-4");
    assert_eq!(sent(&o), start);
}

/// A ring asks for that many sockets, the same one again for any number, and the wheel goes on from there.
#[gpui::test]
fn sockets_are_picked_on_their_rings(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, &gem("tempest-bell"), cx);
    let id = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| woke_price::vaal_gem::is_gem_sockets(f)).unwrap().id);
    let now = |o: &Open| o.panel.read_with(o.cx, |p, _| { let f = p.row(id).unwrap(); (!f.disabled, p.number(NumberBox::Row(id, End2::Min))) });
    let was = place(&mut o, "tip-ring-1");
    for (ring, to) in [("tip-ring-4", (true, Some(4.))), ("tip-ring-2", (true, Some(2.))), ("tip-ring-2", (false, Some(2.)))] {
        press(&mut o, ring);
        assert_eq!(now(&o), to, "{ring}");
        assert_eq!(place(&mut o, "tip-ring-1"), was);
    }
    press(&mut o, "tip-ring-3");
    o.panel.update(o.cx, |p, cx| p.step(NumberBox::Row(id, End2::Min), true, cx));
    assert_eq!(now(&o), (true, Some(4.)));
}

/// The quality only corruption gives is asked for by itself, and the usual layout doesn't keep what it can't show.
#[gpui::test]
fn quality_over_twenty_and_the_usual_layout(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, &gem("tempest-bell-over"), cx);
    assert_eq!(misc(&o)["quality"], json!({ "min": 23, "max": 23 }));
    place(&mut o, "tip-over");
    o.panel.update(o.cx, |p, cx| p.step(NumberBox::Head(Num::Quality, false), false, cx));
    assert_eq!(misc(&o)["quality"], json!({ "min": 22, "max": 22 }));
    let mut o = styled_text(Game::Poe2, &gem("tempest-bell"), cx);
    o.panel.update(o.cx, |p, cx| { p.leave_gem(); p.tooltip.style = Some(false); p.changed(cx) });
    draw(&mut o);
    assert_eq!((&misc(&o)["gem_level"], wants(&o)), (&json!({ "min": 20 }), (None, false)));
}

/// The trade site answers with every level 20: the plain ones are left out, it says so, and more is loaded for the rest.
#[gpui::test]
fn a_plain_twenty_is_left_out(cx: &mut TestAppContext) {
    let site: Trade = Arc::new(|req| {
        if req.path.contains("/search/") { return super::json(200, json!({ "id": "Q", "total": 60, "result": (0..60).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
        let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
        let mut answer = super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
            let n: u32 = id[3..].parse().unwrap();
            let mut props = vec![json!({ "name": "Level", "type": 5, "values": [["20", 1]] })];
            if n % 5 == 0 { props.push(json!({ "name": "", "values": [["+1 Level from Corruption", 1]] })) }
            json!({ "id": id, "item": { "corrupted": true, "identified": true, "properties": props }, "listing": { "indexed": "2026-12-24T01:00:00Z",
                "price": { "type": "~price", "amount": n + 1, "currency": "exalted" }, "account": { "name": format!("{id}#1234"), "lastCharacterName": id, "online": {} }, "whisper": "@x hi" } })
        }).collect::<Vec<_>>() }))?;
        // As the real site: it says how much it allows.
        answer.headers = woke_net::http::Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
        Ok(answer)
    });
    let mut o = open(Game::Poe2, &gem("tempest-bell"), site, |p, _| p, cx);
    o.step("tooltip");
    o.step("search");
    o.until("more pages by itself", |p, _| p.settled() && p.loaded() >= 40);
    draw(&mut o);
    let (loaded, lines) = o.panel.read_with(o.cx, |p, _| (p.loaded(), p.listings.as_ref().unwrap().lines()));
    assert_eq!(lines, loaded.div_ceil(5));
    let said = o.panel.read_with(o.cx, |p, _| p.left_out()).unwrap();
    assert_eq!(said, format!("{lines} of {loaded} shown \u{b7} {} are 20 from the gem", loaded - lines));
    // As it is typed over, the older listings stay as they are.
    o.panel.update(o.cx, |p, cx| p.press_vaal(woke_price::vaal_gem::Vaal::Level(-1), cx));
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lines()), lines);
}
