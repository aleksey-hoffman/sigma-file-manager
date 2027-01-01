// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What the app set up on the dialog, kept next to Windows' dialog (which has no getters for
//! most of it) to build the request for Sigma File Manager.

use sfm_file_dialog_common::{
    DialogControl, DialogControlItem, DialogControlKind, DialogControlValue, FileTypeFilter,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellItem, CDCONTROLSTATEF, CDCS_ENABLED, CDCS_VISIBLE};

#[derive(Clone, Default)]
pub struct Recorded {
    pub title: String,
    pub ok_label: String,
    pub file_name_label: String,
    pub folder: Option<IShellItem>,
    pub default_folder: Option<IShellItem>,
    pub file_name: String,
    pub filters: Vec<FileTypeFilter>,
    pub default_extension: String,
    pub properties: Option<IPropertyStore>,
    pub controls: CustomControls,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Shown(DialogControlKind),
    /// Push buttons, menus and the Open button's drop-down call the app back while the dialog
    /// is open, which the picker can't do.
    PushButton,
    Menu,
    OpenDropDown,
}

#[derive(Clone, Debug)]
struct RecordedItem {
    id: u32,
    label: String,
    state: CDCONTROLSTATEF,
}

#[derive(Clone, Debug)]
struct RecordedControl {
    id: u32,
    kind: ControlKind,
    label: String,
    items: Vec<RecordedItem>,
    selected_item: Option<u32>,
    checked: bool,
    text: String,
    state: CDCONTROLSTATEF,
    group_id: Option<u32>,
}

/// A value the user changed in the picker, in the order of the controls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlChange {
    Selected { control: u32, item: u32 },
    Checked { control: u32, checked: bool },
    Text { control: u32, text: String },
}

/// The label without the "&" marks of Windows' access keys, which the picker doesn't have: "&Save"
/// gives "Save" and "保存(&S)" gives "保存". "&&" is a plain "&".
pub fn without_access_keys(label: &str) -> String {
    let mut text = String::with_capacity(label.len());
    let mut rest = label;
    while let Some(position) = rest.find('&') {
        let (before, marked) = rest.split_at(position);
        let mut after_mark = marked[1..].chars();
        let key = after_mark.next();
        let after_key = after_mark.as_str();
        match (before.strip_suffix('('), key, after_key.strip_prefix(')')) {
            (Some(before_key), Some(key), Some(after_bracket)) if key != '&' => {
                text.push_str(before_key.trim_end());
                rest = after_bracket;
            }
            _ => {
                text.push_str(before);
                text.extend(key);
                rest = after_key;
            }
        }
    }
    text.push_str(rest);
    text
}

fn is_set(state: CDCONTROLSTATEF, flag: CDCONTROLSTATEF) -> bool {
    (state & flag) == flag
}

#[derive(Clone, Debug, Default)]
pub struct CustomControls {
    controls: Vec<RecordedControl>,
    open_group: Option<u32>,
}

impl CustomControls {
    fn control_mut(&mut self, id: u32) -> Option<&mut RecordedControl> {
        self.controls.iter_mut().find(|control| control.id == id)
    }

    pub fn add(&mut self, id: u32, kind: ControlKind, label: String) {
        let group_id = match kind {
            ControlKind::Shown(DialogControlKind::VisualGroup) => None,
            _ => self.open_group,
        };
        self.controls.retain(|control| control.id != id);
        self.controls.push(RecordedControl {
            id,
            kind,
            label,
            items: Vec::new(),
            selected_item: None,
            checked: false,
            text: String::new(),
            state: CDCS_ENABLED | CDCS_VISIBLE,
            group_id,
        });
    }

    pub fn start_group(&mut self, id: u32, label: String) {
        self.add(
            id,
            ControlKind::Shown(DialogControlKind::VisualGroup),
            label,
        );
        self.open_group = Some(id);
    }

    pub fn end_group(&mut self) {
        self.open_group = None;
    }

    pub fn set_label(&mut self, id: u32, label: String) {
        if let Some(control) = self.control_mut(id) {
            control.label = label;
        }
    }

    pub fn set_state(&mut self, id: u32, state: CDCONTROLSTATEF) {
        if let Some(control) = self.control_mut(id) {
            control.state = state;
        }
    }

    pub fn set_text(&mut self, id: u32, text: String) {
        if let Some(control) = self.control_mut(id) {
            control.text = text;
        }
    }

    pub fn set_checked(&mut self, id: u32, checked: bool) {
        if let Some(control) = self.control_mut(id) {
            control.checked = checked;
        }
    }

    pub fn add_item(&mut self, id: u32, item_id: u32, label: String) {
        if let Some(control) = self.control_mut(id) {
            control.items.retain(|item| item.id != item_id);
            control.items.push(RecordedItem {
                id: item_id,
                label,
                state: CDCS_ENABLED | CDCS_VISIBLE,
            });
        }
    }

    pub fn remove_item(&mut self, id: u32, item_id: u32) {
        if let Some(control) = self.control_mut(id) {
            control.items.retain(|item| item.id != item_id);
            if control.selected_item == Some(item_id) {
                control.selected_item = None;
            }
        }
    }

    pub fn remove_all_items(&mut self, id: u32) {
        if let Some(control) = self.control_mut(id) {
            control.items.clear();
            control.selected_item = None;
        }
    }

    pub fn set_item_state(&mut self, id: u32, item_id: u32, state: CDCONTROLSTATEF) {
        if let Some(item) = self
            .control_mut(id)
            .and_then(|control| control.items.iter_mut().find(|item| item.id == item_id))
        {
            item.state = state;
        }
    }

    pub fn set_item_label(&mut self, id: u32, item_id: u32, label: String) {
        if let Some(item) = self
            .control_mut(id)
            .and_then(|control| control.items.iter_mut().find(|item| item.id == item_id))
        {
            item.label = label;
        }
    }

    pub fn set_selected_item(&mut self, id: u32, item_id: u32) {
        if let Some(control) = self.control_mut(id) {
            control.selected_item = Some(item_id);
        }
    }

    /// True when a control calls the app back while the dialog is open.
    pub fn needs_windows_dialog(&self) -> bool {
        self.controls
            .iter()
            .any(|control| !matches!(control.kind, ControlKind::Shown(_)))
    }

    pub fn for_request(&self) -> Vec<DialogControl> {
        self.controls
            .iter()
            .filter(|control| is_set(control.state, CDCS_VISIBLE))
            .filter_map(|control| {
                let ControlKind::Shown(kind) = control.kind else {
                    return None;
                };
                Some(DialogControl {
                    id: control.id,
                    kind,
                    label: without_access_keys(&control.label),
                    items: control
                        .items
                        .iter()
                        .map(|item| DialogControlItem {
                            id: item.id,
                            label: if kind == DialogControlKind::RadioButtonList {
                                without_access_keys(&item.label)
                            } else {
                                item.label.clone()
                            },
                            enabled: is_set(item.state, CDCS_ENABLED),
                            visible: is_set(item.state, CDCS_VISIBLE),
                        })
                        .collect(),
                    selected_item: control.selected_item,
                    checked: control.checked,
                    text: control.text.clone(),
                    enabled: is_set(control.state, CDCS_ENABLED),
                    visible: true,
                    group_id: control.group_id,
                })
            })
            .collect()
    }

    /// The values the user changed, compared with what the app had set.
    pub fn changes(&self, values: &[DialogControlValue]) -> Vec<ControlChange> {
        self.controls
            .iter()
            .filter_map(|control| {
                let value = values.iter().find(|value| value.id == control.id)?;
                let ControlKind::Shown(kind) = control.kind else {
                    return None;
                };
                match kind {
                    DialogControlKind::ComboBox | DialogControlKind::RadioButtonList => {
                        let item = value.selected_item?;
                        let is_known_item = control.items.iter().any(|known| known.id == item);
                        (is_known_item && control.selected_item != Some(item)).then_some(
                            ControlChange::Selected {
                                control: control.id,
                                item,
                            },
                        )
                    }
                    DialogControlKind::CheckButton => {
                        (control.checked != value.checked).then_some(ControlChange::Checked {
                            control: control.id,
                            checked: value.checked,
                        })
                    }
                    DialogControlKind::EditBox => {
                        (control.text != value.text).then(|| ControlChange::Text {
                            control: control.id,
                            text: value.text.clone(),
                        })
                    }
                    DialogControlKind::Text
                    | DialogControlKind::Separator
                    | DialogControlKind::VisualGroup => None,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(id: u32, selected_item: Option<u32>, checked: bool, text: &str) -> DialogControlValue {
        DialogControlValue {
            id,
            selected_item,
            checked,
            text: text.to_string(),
        }
    }

    fn sample_controls() -> CustomControls {
        let mut controls = CustomControls::default();
        controls.start_group(1, "Encoding:".to_string());
        controls.add(
            2,
            ControlKind::Shown(DialogControlKind::ComboBox),
            String::new(),
        );
        controls.add_item(2, 10, "UTF-8".to_string());
        controls.add_item(2, 11, "UTF-16".to_string());
        controls.set_selected_item(2, 10);
        controls.end_group();
        controls.add(
            3,
            ControlKind::Shown(DialogControlKind::CheckButton),
            "Read-only".to_string(),
        );
        controls.add(
            4,
            ControlKind::Shown(DialogControlKind::EditBox),
            String::new(),
        );
        controls.set_text(4, "draft".to_string());
        controls
    }

    #[test]
    fn controls_added_inside_a_visual_group_belong_to_it() {
        let request = sample_controls().for_request();
        let ids_and_groups: Vec<(u32, Option<u32>)> = request
            .iter()
            .map(|control| (control.id, control.group_id))
            .collect();
        assert_eq!(
            ids_and_groups,
            vec![(1, None), (2, Some(1)), (3, None), (4, None)]
        );
        assert_eq!(request[1].selected_item, Some(10));
    }

    #[test]
    fn access_key_marks_are_removed_from_labels() {
        for (label, expected) in [
            ("&Encoding:", "Encoding:"),
            ("Save &as", "Save as"),
            ("Save && close", "Save & close"),
            ("保存(&S)", "保存"),
            ("File name (&N):", "File name:"),
            ("Trailing &", "Trailing "),
            ("Size (KB)", "Size (KB)"),
        ] {
            assert_eq!(without_access_keys(label), expected);
        }
    }

    #[test]
    fn a_combo_box_item_keeps_its_ampersand_as_in_windows_dialog() {
        let mut controls = sample_controls();
        controls.add_item(2, 12, "Black & white".to_string());
        controls.add(
            5,
            ControlKind::Shown(DialogControlKind::RadioButtonList),
            String::new(),
        );
        controls.add_item(5, 20, "&Landscape".to_string());
        let request = controls.for_request();
        assert_eq!(request[1].items[2].label, "Black & white");
        assert_eq!(request[4].items[0].label, "Landscape");
    }

    #[test]
    fn hidden_controls_are_left_out_and_disabled_ones_say_so() {
        let mut controls = sample_controls();
        controls.set_state(3, CDCS_VISIBLE);
        controls.set_state(4, CDCS_ENABLED);
        controls.set_item_state(2, 11, CDCS_ENABLED);
        let request = controls.for_request();
        assert!(request.iter().all(|control| control.id != 4));
        let check_button = request.iter().find(|control| control.id == 3).unwrap();
        assert!(!check_button.enabled);
        let combo_box = request.iter().find(|control| control.id == 2).unwrap();
        assert!(!combo_box.items[1].visible && combo_box.items[1].enabled);
    }

    #[test]
    fn only_changed_values_are_reported_in_control_order() {
        let controls = sample_controls();
        let changes = controls.changes(&[
            value(4, None, false, "final"),
            value(3, None, true, ""),
            value(2, Some(10), false, ""),
        ]);
        assert_eq!(
            changes,
            vec![
                ControlChange::Checked {
                    control: 3,
                    checked: true
                },
                ControlChange::Text {
                    control: 4,
                    text: "final".to_string()
                },
            ]
        );

        let changes = controls.changes(&[value(2, Some(11), false, "")]);
        assert_eq!(
            changes,
            vec![ControlChange::Selected {
                control: 2,
                item: 11
            }]
        );
        assert!(controls
            .changes(&[value(2, Some(99), false, "")])
            .is_empty());
    }

    #[test]
    fn push_buttons_menus_and_drop_downs_need_windows_dialog() {
        let mut controls = sample_controls();
        assert!(!controls.needs_windows_dialog());
        controls.add(9, ControlKind::OpenDropDown, String::new());
        assert!(controls.needs_windows_dialog());
        assert!(controls.for_request().iter().all(|control| control.id != 9));
    }
}
