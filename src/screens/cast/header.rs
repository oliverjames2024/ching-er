//! The cast header: method select and Start over, plus the confirm dialog.

use crate::actions;
use crate::copy;
use crate::state::{Dialog, Ui};
use crate::theme::{Theme, metrics};
use iching::{CastMethod, labels};
use rune::{El, Tx, row};
use rune_kit::{
    Button, ButtonVariant, Dialog as KitDialog, Select, SelectAppearance, SelectOption,
};

const METHODS: [CastMethod; 3] = [
    CastMethod::ThreeCoins,
    CastMethod::YarrowOdds,
    CastMethod::Manual,
];

fn id(m: CastMethod) -> &'static str {
    match m {
        CastMethod::ThreeCoins => "three_coins",
        CastMethod::YarrowOdds => "yarrow_odds",
        CastMethod::Manual => "manual",
    }
}

pub fn header(ui: &Ui, th: &Theme, layer: &mut Vec<El>) -> El {
    let c = &ui.cast;
    let locked = !c.partial.is_empty();
    let options: Vec<SelectOption> = METHODS
        .iter()
        .map(|m| SelectOption::new(id(*m), labels::method_title(*m)))
        .collect();
    let mut select = Select::options("cast/method", &options)
        .appearance(SelectAppearance::Field)
        .width(168.0)
        .label(copy::METHOD_LABEL)
        .current(Some(id(c.method())))
        .open_state(&ui.method_picker, |s: &mut Ui| &mut s.method_picker)
        .on_choose(|s: &mut Ui, choice: &str, _tx: &mut Tx| {
            if let Some(m) = METHODS.iter().find(|m| id(**m) == choice) {
                actions::set_method(s, *m);
            }
        })
        .disabled(locked);
    if locked {
        select = select.help(copy::METHOD_LOCKED_HELP);
    }
    let start_over = Button::new(copy::START_OVER)
        .variant(ButtonVariant::Ghost)
        .disabled(!locked)
        .on_press(actions::request_start_over)
        .build(&th.kit)
        .key("cast/start-over");
    confirm(ui, th, layer);
    row()
        .key("cast/header")
        .w_full()
        .justify_end()
        .items_center()
        .gap(metrics::SPACE[4])
        .child(select.build(&th.kit, layer).key("cast/method-select"))
        .child(start_over)
}

fn confirm(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    let k = &th.kit;
    let actions_row = row()
        .w_full()
        .padding(metrics::SPACE[5])
        .gap(metrics::SPACE[3])
        .justify_end()
        .child(
            Button::new(copy::CANCEL)
                .variant(ButtonVariant::Ghost)
                .on_press(actions::cancel_dialog)
                .build(k)
                .key("cast/start-over-cancel"),
        )
        .child(
            Button::new(copy::START_OVER)
                .variant(ButtonVariant::Danger)
                .on_press(actions::start_over)
                .build(k)
                .key("cast/start-over-confirm"),
        );
    KitDialog::new("cast-start-over", copy::START_OVER_TITLE)
        .description(copy::START_OVER_BODY)
        .width(400.0)
        .fit()
        .open(ui.dialog == Some(Dialog::ConfirmStartOver))
        .on_close(actions::cancel_dialog)
        .child(actions_row)
        .build(k, layer);
}
