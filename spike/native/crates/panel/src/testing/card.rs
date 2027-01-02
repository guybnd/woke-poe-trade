//! poe.ninja's card beside the mouse, and what a point of its line says.
use super::*;
use gpui::AppContext as _;
use crate::ninja::{InstantCard, Span};
use serde_json::{Value, json};

const HOUR: f64 = 3_600_000.;

/// The rates of a point are those of its time: the orbs a price is read in move as well.
#[gpui::test]
fn a_point_of_the_line_says_what_it_was(cx: &mut TestAppContext) {
    let o = open(Game::Poe2, &item(Game::Poe2, "RareItem"), empty(), |p, _| p, cx);
    let (kit, market) = o.panel.read_with(o.cx, |p, _| (p.kit.clone(), p.market.clone().unwrap()));
    let text = "Item Class: Stackable Currency\r\nRarity: Currency\r\nExalted Orb\r\n--------\r\nStack Size: 1/20\r\n--------\r\nx";
    let start = market.client.now() - 20. * HOUR;
    let about = crate::ninja::About { item: Arc::new(parse(&kit.data, text).unwrap()), data: kit.data.clone(), market, league: "Standard".into(), unit: Default::default(), league_start: None, chances: None, own: Default::default(), unid: None };
    let card = o.cx.new(|cx| {
        let mut c = InstantCard::new(about, Span::Day);
        c.read_saved(Arc::new(move |q: Value| {
            let name = q["names"][0].as_str().unwrap().to_owned();
            // An exalt was a tenth of a chaos and a divine 8, then half and 100.
            let prices = if name == "Divine Orb" { [8., 100., 100.] } else { [0.1, 0.5, 0.5] };
            Some(json!({ "times": [start, start + 10. * HOUR, start + 19. * HOUR], "rows": { format!("{name}\0"): prices } }))
        }), cx);
        c
    });
    let end = Instant::now() + Duration::from_secs(20);
    let says = |o: &mut Open, i: usize| card.read_with(o.cx, |c, _| {
        let line = c.saved_line();
        let (when, rows, since) = c.then(line.get(i)?, line.last()?);
        Some((when, rows.iter().map(|r| format!("{} {} = {} {}", r.left.n, r.left.of, r.right.n, r.right.of)).collect::<Vec<_>>(), since))
    });
    let mut o = o;
    while card.read_with(o.cx, |c, _| c.saved_line().len()) < 3 { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(3)); o.cx.run_until_parked() }
    let (when, rows, since) = says(&mut o, 0).unwrap();
    assert!(when.contains(", ") && when.contains(':'), "{when}");
    assert_eq!((rows, since.map(f64::round)), (vec!["1 c = 10 item".to_string(), "1 div = 80 item".into()], Some(400.)));
    assert_eq!(says(&mut o, 1).unwrap().1, ["1 c = 2 item", "1 div = 200 item"]);
}
