use rune::tok::{self, Family, TextStyle};
use rune::{AppSpec, Color, Cx, El, Spring, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit, PaletteSeed};
use std::f32::consts::PI;

#[derive(Default)]
struct State { turns: u32, heads: bool }

const SERIF: TextStyle = TextStyle::new(17.0, 400.0).lh(26.0).family(Family::Named("Iowan Old Style, Charter, Georgia"));

fn kit(dark: bool) -> Kit {
    if dark { Kit::from_palette(PaletteSeed { bg: Color::srgb(0x15130F), fg: Color::srgb(0xEDE6D8), accent: Color::srgb(0xE0604A) }) }
    else { Kit::from_palette(PaletteSeed { bg: Color::srgb(0xF6F1E7), fg: Color::srgb(0x1C1A17), accent: Color::srgb(0xB23A2B) }) }
}

fn face(key: &str, angle: f32, fill: Color, glyph: &str, ink: Color) -> El {
    el().key(key).size(96.0, 96.0).radius(48.0).fill(fill).absolute(0.0, 0.0).center()
        .rotate_y(angle).rotate_y_motion(Spring::new(0.9, 0.15))
        .child(text(glyph).font(TextStyle::new(40.0, 600.0)).color(ink))
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = kit(cx.system_dark());
    let base = s.turns as f32 * 2.0 * PI + if s.heads { 0.0 } else { PI };
    let coin = el().key("coin").size(96.0, 96.0)
        .child(face("front", base, k.c.layer_02, "陽", k.c.text_base))
        .child(face("back", base + PI, k.c.layer_02, "陰", k.c.text_base));
    let para = text("Khien (represents) what is great and originating, penetrating, advantageous, correct and firm.")
        .font(SERIF).color(k.c.text_base).wrap().w(360.0);
    let btn = Button::new("Toss").variant(ButtonVariant::Contrast)
        .on_press(|s: &mut State| { s.turns += 3; s.heads = !s.heads; }).build(&k).key("toss");
    col().w_full().h_full().center().gap(20.0).fill(k.c.bg_base)
        .child(row().child(coin)).child(para).child(btn)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[("tails", |s| s.heads = false), ("heads", |s| s.heads = true)],
        ..AppSpec::new("Spike", (480.0, 360.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};
    #[test]
    fn toss_flips() {
        let mut rt = Runtime::new(State::default(), view, (480.0, 360.0), Env { system_dark: false, scale: 2.0 });
        rt.frame(0.0);
        let (x, y) = rt.find("toss").unwrap();
        rt.pointer_down(x, y); rt.pointer_up(x, y);
        for _ in 0..120 { rt.frame(1.0 / 60.0); }
        assert!(rt.state.heads && rt.state.turns == 3);
    }
}
