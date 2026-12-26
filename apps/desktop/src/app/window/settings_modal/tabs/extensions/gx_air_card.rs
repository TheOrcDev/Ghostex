//! The choices on Gx Air's card (Settings > Extensions > Beta), shown while it is on: they are
//! Gx Air's own, so nothing about them is said while it is off.

use gpui::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, px};
use gpui_component::v_flex;
use serde_json::{Value, json};

use super::super::super::catalog::SettingOption;
use super::super::super::fields::settings_segmented;
use super::super::super::palette::SettingsPalette;
use super::super::super::store::SettingsValues;
use super::ExtensionsTab;
use super::cards::card_option_row;

/// Each setting's key, caption and choices; the first choice is its default.
const CHOICES: [(&str, &str, [(&str, &str); 2]); 2] = [
    (
        "gxAirShowBig",
        "Big picture",
        [("Ghost", "ghost"), ("Icon", "icon")],
    ),
    (
        "gxAirOpenPages",
        "Open Live pages",
        [("Popup", "popup"), ("Beside the chat", "beside")],
    ),
];

pub(super) fn gx_air_choices(
    p: &SettingsPalette,
    values: &SettingsValues,
    cx: &mut Context<ExtensionsTab>,
) -> AnyElement {
    let rows = CHOICES.map(|(key, caption, choices)| {
        let options = choices.map(|(label, value)| SettingOption {
            label: label.to_string(),
            value: value.to_string(),
        });
        let saved = values.map().get(key).and_then(Value::as_str);
        let selected = if saved == Some(choices[1].1) {
            choices[1].1
        } else {
            choices[0].1
        };
        let control = settings_segmented(
            p,
            key,
            &options,
            Some(selected),
            move |page: &mut ExtensionsTab, value, _, cx| {
                page.store
                    .update(cx, |store, cx| store.update_setting(key, json!(value), cx));
            },
            cx,
        );
        card_option_row(p, ghostex_i18n::tr(caption).to_string(), control)
    });
    v_flex()
        .w_full()
        .pt(px(4.0))
        .gap(px(8.0))
        .children(rows)
        .into_any_element()
}
