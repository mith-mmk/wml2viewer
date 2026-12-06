use crate::configs::resourses::{FontSizePreset, apply_resources};
use crate::dependent::plugins::{discover_plugin_modules, set_runtime_plugin_config};
use crate::dependent::{
    clean_system_integration, default_download_dir, pick_save_directory,
    register_system_file_associations, system_locale,
};
use crate::drawers::affine::InterpolationAlgorithm;
use crate::filesystem::set_archive_zip_workaround;
use crate::options::{
    AppConfig, EndOfFolderOption, FileActionSlot, FolderRefreshMode, KeyBinding, NavigationOptions,
    PaneSide, TransitionEffect, ViewerAction, default_key_mapping,
};
use crate::ui::i18n::UiTextKey;
use crate::ui::input::dispatch::{
    MOUSE_WHEEL_DOWN_BINDING, MOUSE_WHEEL_UP_BINDING, canonical_key_binding_name,
    is_pointer_binding_name, key_event_binding_name, pointer_button_binding_name,
};
use crate::ui::menu::fileviewer::thumbnail::set_thumbnail_workaround;
use crate::ui::menu::style;
use crate::ui::render::interpolation_label;
use crate::ui::viewer::options::{
    BackgroundStyle, MangaSeparatorStyle, RenderScaleMode, WindowUiTheme, ZoomOption,
};
use crate::ui::viewer::{
    KeyMappingRowDraft, SettingsDraftState, SettingsTab, ViewerApp, build_settings_draft,
    join_search_paths, key_mapping_rows_from_map, parse_search_paths,
};
use eframe::egui;
use std::collections::{HashMap, HashSet};

const SETTINGS_MIN_WIDTH: f32 = 560.0;
const SETTINGS_MIN_HEIGHT: f32 = 360.0;
const SETTINGS_DEFAULT_WIDTH: f32 = 760.0;
const SETTINGS_DEFAULT_HEIGHT: f32 = 560.0;
const SETTINGS_FOOTER_HEIGHT: f32 = 44.0;
const SETTINGS_SIDEBAR_BREAKPOINT: f32 = 900.0;
const SETTINGS_MAXIMIZED_BREAKPOINT: f32 = 640.0;
const INPUT_BINDING_CARDS_BREAKPOINT: f32 = 780.0;
const INPUT_ACTION_FIELD_WIDTH: f32 = 220.0;
const INPUT_KEY_FIELD_WIDTH: f32 = 180.0;
const INPUT_MODIFIER_FIELD_WIDTH: f32 = 56.0;
const INPUT_REMOVE_FIELD_WIDTH: f32 = 64.0;
const TRANSITION_EFFECTS: &[TransitionEffect] = &[
    TransitionEffect::None,
    TransitionEffect::Fade,
    TransitionEffect::SlideRightToLeft,
    TransitionEffect::SlideLeftToRight,
    TransitionEffect::SlideTopToBottom,
    TransitionEffect::SlideBottomToTop,
    TransitionEffect::SpiralWipeIn,
    TransitionEffect::SpiralWipeOut,
];
const INPUT_COLUMN_SPACING: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsLayoutMode {
    Sidebar,
    Selector,
    Maximized,
}

fn settings_layout_mode(width: f32) -> SettingsLayoutMode {
    if width < SETTINGS_MAXIMIZED_BREAKPOINT {
        SettingsLayoutMode::Maximized
    } else if width < SETTINGS_SIDEBAR_BREAKPOINT {
        SettingsLayoutMode::Selector
    } else {
        SettingsLayoutMode::Sidebar
    }
}

fn input_bindings_layout_uses_cards(width: f32) -> bool {
    width < INPUT_BINDING_CARDS_BREAKPOINT
}

impl ViewerApp {
    pub(crate) fn settings_ui(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }

        if self.settings_draft.is_none() {
            self.reset_settings_draft_to_live();
        }
        let Some(mut draft_state) = self.settings_draft.take() else {
            return;
        };

        let initial_live_plugins = self.plugins.clone();
        let mut open = self.show_settings;
        let mut apply_requested = false;
        let mut reload_requested = false;
        let mut cancel_requested = false;
        let content_rect = ctx.content_rect();
        let settings_default_size = settings_dialog_default_size(content_rect, self.settings_tab);
        let settings_min_width = settings_dialog_min_width(content_rect, self.settings_tab);

        egui::Window::new(self.text(UiTextKey::Settings))
            .title_bar(false)
            .open(&mut open)
            .resizable(true)
            .frame(style::settings_frame(ctx))
            .default_size(settings_default_size)
            .min_width(settings_min_width)
            .min_height(SETTINGS_MIN_HEIGHT.min(content_rect.height().max(1.0)))
            .max_size(egui::vec2(
                (content_rect.width() - 16.0).max(1.0),
                (content_rect.height() - 16.0).max(1.0),
            ))
            .show(ctx, |ui| {
                match settings_layout_mode(ui.available_width()) {
                    SettingsLayoutMode::Sidebar => ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(156.0);
                            ui.heading(
                                egui::RichText::new(self.text(UiTextKey::Settings)).strong(),
                            );
                            ui.label(
                                egui::RichText::new("wml2viewer")
                                    .small()
                                    .color(ui.visuals().weak_text_color()),
                            );
                            ui.add_space(14.0);
                            self.settings_tab_strip(ui);
                        });
                        ui.separator();
                        ui.vertical(|ui| self.settings_tab_content_ui(ui, &mut draft_state));
                    }),
                    SettingsLayoutMode::Selector | SettingsLayoutMode::Maximized => {
                        ui.vertical(|ui| {
                            self.settings_tab_bar(ui);
                            ui.add_space(6.0);
                            self.settings_tab_content_ui(ui, &mut draft_state);
                        })
                    }
                };

                ui.separator();
                ui.horizontal(|ui| {
                    if style::button(ui, style::ButtonKind::Ghost, self.text(UiTextKey::Undo))
                        .clicked()
                    {
                        draft_state = build_settings_draft(&self.current_config());
                    }
                    if style::button(ui, style::ButtonKind::Ghost, self.text(UiTextKey::Reset))
                        .clicked()
                    {
                        draft_state = build_settings_draft(&AppConfig::default());
                    }
                    if style::button(
                        ui,
                        style::ButtonKind::Ghost,
                        self.text(UiTextKey::ReloadCurrent),
                    )
                    .clicked()
                    {
                        reload_requested = true;
                    }
                    if style::button(ui, style::ButtonKind::Ghost, self.text(UiTextKey::Help))
                        .clicked()
                    {
                        self.open_help();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if style::button(
                            ui,
                            style::ButtonKind::Primary,
                            self.text(UiTextKey::Apply),
                        )
                        .clicked()
                        {
                            apply_requested = true;
                        }
                        if style::button(
                            ui,
                            style::ButtonKind::Secondary,
                            self.text(UiTextKey::Cancel),
                        )
                        .clicked()
                        {
                            cancel_requested = true;
                        }
                    });
                });
            });

        if cancel_requested {
            open = false;
        }
        if reload_requested {
            let _ = self.reload_current();
        }
        if apply_requested {
            self.settings_draft = Some(draft_state.clone());
            let previous = self.current_config();
            self.apply_settings_draft(ctx);
            self.finish_settings_apply(ctx, previous, initial_live_plugins);
            open = false;
        } else if open {
            self.settings_draft = Some(draft_state);
        }

        if !open {
            self.close_settings_dialog();
        } else {
            self.show_settings = true;
        }
    }

    fn settings_tab_strip(&mut self, ui: &mut egui::Ui) {
        let viewer_text = self.text(UiTextKey::Viewer);
        let input_text = self.text(UiTextKey::Input);
        let render_text = self.text(UiTextKey::Render);
        let window_text = self.text(UiTextKey::Window);
        let navigation_text = self.text(UiTextKey::Navigation);
        let plugins_text = self.text(UiTextKey::Plugins);
        let resources_text = self.text(UiTextKey::Resources);
        let system_text = self.text(UiTextKey::System);
        for (tab, label) in [
            (SettingsTab::Viewer, viewer_text),
            (SettingsTab::Input, input_text),
            (SettingsTab::Render, render_text),
            (SettingsTab::Window, window_text),
            (SettingsTab::Navigation, navigation_text),
            (SettingsTab::Plugins, plugins_text),
            (SettingsTab::Resources, resources_text),
            (SettingsTab::System, system_text),
        ] {
            if style::sidebar_tab(ui, self.settings_tab == tab, label).clicked() {
                self.settings_tab = tab;
                ui.ctx().request_repaint();
            }
            ui.add_space(2.0);
        }
    }

    fn settings_tab_bar(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::horizontal()
            .id_salt("settings_tab_bar")
            .max_height(style::CONTROL_HEIGHT + 8.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for tab in [
                        SettingsTab::Viewer,
                        SettingsTab::Input,
                        SettingsTab::Render,
                        SettingsTab::Window,
                        SettingsTab::Navigation,
                        SettingsTab::Plugins,
                        SettingsTab::Resources,
                        SettingsTab::System,
                    ] {
                        let label = self.settings_tab_title(tab);
                        if style::top_tab(ui, self.settings_tab == tab, label).clicked() {
                            self.settings_tab = tab;
                            ui.ctx().request_repaint();
                        }
                    }
                });
            });
    }

    fn settings_tab_content_ui(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let selected_tab = self.settings_tab;
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new(self.settings_tab_title(selected_tab)).strong());
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Preferences")
                    .small()
                    .color(ui.visuals().weak_text_color()),
            );
        });
        ui.add_space(8.0);
        let body_height = (ui.available_height() - SETTINGS_FOOTER_HEIGHT).max(120.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(body_height)
            .show(ui, |ui| match selected_tab {
                SettingsTab::Viewer => self.settings_viewer_tab(ui, draft_state),
                SettingsTab::Input => self.settings_input_tab(ui, draft_state),
                SettingsTab::Plugins => self.settings_plugins_tab(ui, draft_state),
                SettingsTab::Resources => self.settings_resources_tab(ui, draft_state),
                SettingsTab::Render => self.settings_render_tab(ui, draft_state),
                SettingsTab::Window => self.settings_window_tab(ui, draft_state),
                SettingsTab::Navigation => self.settings_navigation_tab(ui, draft_state),
                SettingsTab::System => self.settings_system_tab(ui),
            });
    }

    fn settings_tab_title(&self, tab: SettingsTab) -> &'static str {
        match tab {
            SettingsTab::Viewer => self.text(UiTextKey::Viewer),
            SettingsTab::Input => self.text(UiTextKey::Input),
            SettingsTab::Render => self.text(UiTextKey::Render),
            SettingsTab::Window => self.text(UiTextKey::Window),
            SettingsTab::Navigation => self.text(UiTextKey::Navigation),
            SettingsTab::Plugins => self.text(UiTextKey::Plugins),
            SettingsTab::Resources => self.text(UiTextKey::Resources),
            SettingsTab::System => self.text(UiTextKey::System),
        }
    }

    fn settings_viewer_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        style::settings_card(ui, |ui| {
            ui.checkbox(&mut draft.viewer.animation, self.text(UiTextKey::Animation));
            ui.checkbox(&mut draft.viewer.grayscale, self.text(UiTextKey::Grayscale));
            ui.checkbox(
                &mut draft.viewer.manga_mode,
                self.text(UiTextKey::MangaMode),
            );
            ui.checkbox(
                &mut draft.viewer.manga_right_to_left,
                self.text(UiTextKey::MangaRightToLeft),
            );
            ui.separator();
            ui.label(self.text(UiTextKey::Transition));
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::TransitionEffect));
                egui::ComboBox::from_id_salt("transition_effect")
                    .selected_text(transition_effect_label(
                        self,
                        draft.viewer.transition.effect,
                    ))
                    .show_ui(ui, |ui| {
                        for &effect in TRANSITION_EFFECTS {
                            ui.selectable_value(
                                &mut draft.viewer.transition.effect,
                                effect,
                                transition_effect_label(self, effect),
                            );
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::TransitionDurationMs));
                ui.add(
                    egui::DragValue::new(&mut draft.viewer.transition.duration_ms)
                        .range(1..=2000)
                        .speed(5.0),
                );
            });
            ui.separator();
            ui.label(self.text(UiTextKey::Separator));
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::SeparatorStyle));
                egui::ComboBox::from_id_salt("manga_separator_style")
                    .selected_text(match draft.viewer.manga_separator.style {
                        MangaSeparatorStyle::None => self.text(UiTextKey::None),
                        MangaSeparatorStyle::Solid => self.text(UiTextKey::Solid),
                        MangaSeparatorStyle::Shadow => self.text(UiTextKey::Shadow),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.viewer.manga_separator.style,
                            MangaSeparatorStyle::None,
                            self.text(UiTextKey::None),
                        );
                        ui.selectable_value(
                            &mut draft.viewer.manga_separator.style,
                            MangaSeparatorStyle::Solid,
                            self.text(UiTextKey::Solid),
                        );
                        ui.selectable_value(
                            &mut draft.viewer.manga_separator.style,
                            MangaSeparatorStyle::Shadow,
                            self.text(UiTextKey::Shadow),
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::SeparatorPixels));
                ui.add(
                    egui::DragValue::new(&mut draft.viewer.manga_separator.pixels)
                        .range(0.0..=64.0)
                        .speed(0.25),
                );
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::SeparatorColor));
                ui.color_edit_button_srgba_unmultiplied(&mut draft.viewer.manga_separator.color);
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::Background));
                if ui.button(self.text(UiTextKey::Black)).clicked() {
                    draft.viewer.background = BackgroundStyle::Solid([0, 0, 0, 255]);
                }
                if ui.button(self.text(UiTextKey::Gray)).clicked() {
                    draft.viewer.background = BackgroundStyle::Solid([48, 48, 48, 255]);
                }
                if ui.button(self.text(UiTextKey::Tile)).clicked() {
                    draft.viewer.background = BackgroundStyle::Tile {
                        color1: [32, 32, 32, 255],
                        color2: [80, 80, 80, 255],
                        size: 16,
                    };
                }
            });
        });
    }

    fn settings_plugins_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        style::settings_card(ui, |ui| {
            let japanese = self.applied_locale.starts_with("ja");
            ui.heading(if japanese {
                "画像形式ごとの優先デコーダー"
            } else {
                "Preferred decoder by image format"
            });
            let inherit = if japanese {
                "共通設定を継承"
            } else {
                "Inherit global settings"
            };
            ui.label(if japanese {
                "有効なプラグインを優先します。利用できない場合は従来の読込順に戻ります。"
            } else {
                "Prefer an enabled plugin. If unavailable, use the existing decode fallback."
            });
            egui::Grid::new("format_decoder_overrides")
                .num_columns(2)
                .show(ui, |ui| {
                    for &(label, mime) in crate::dependent::plugins::PLUGIN_FORMATS {
                        ui.label(label);
                        let mut selected =
                            draft.plugins.format_decoder(mime).unwrap_or("").to_string();
                        let previous = selected.clone();
                        egui::ComboBox::from_id_salt(("format_decoder", mime))
                            .selected_text(if selected.is_empty() {
                                inherit
                            } else {
                                &selected
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut selected, String::new(), inherit);
                                ui.selectable_value(
                                    &mut selected,
                                    "internal".to_string(),
                                    "internal",
                                );
                                ui.add_enabled_ui(draft.plugins.ffmpeg.enable, |ui| {
                                    ui.selectable_value(
                                        &mut selected,
                                        "ffmpeg".to_string(),
                                        "ffmpeg",
                                    );
                                });
                                ui.add_enabled_ui(
                                    cfg!(target_os = "windows") && draft.plugins.system.enable,
                                    |ui| {
                                        ui.selectable_value(
                                            &mut selected,
                                            "system".to_string(),
                                            "system (Windows)",
                                        );
                                    },
                                );
                                ui.add_enabled_ui(
                                    cfg!(all(target_os = "windows", target_arch = "x86_64"))
                                        && draft.plugins.susie64.enable,
                                    |ui| {
                                        ui.selectable_value(
                                            &mut selected,
                                            "susie64".to_string(),
                                            "susie64 (Windows x64)",
                                        );
                                    },
                                );
                            });
                        if selected != previous {
                            draft.plugins.set_format_decoder(
                                mime,
                                if selected.is_empty() {
                                    None
                                } else {
                                    Some(&selected)
                                },
                            );
                        }
                        ui.end_row();
                    }
                });
            if ui
                .button(if japanese {
                    "形式別設定をすべて解除"
                } else {
                    "Reset all format overrides"
                })
                .clicked()
            {
                draft.plugins.formats.clear();
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("internal priority");
                ui.add(
                    egui::DragValue::new(&mut draft.plugins.internal_priority)
                        .range(-1000..=1000)
                        .speed(10.0),
                );
            });
            if !cfg!(target_os = "linux") {
                ui.separator();
                ui.heading("susie64");
                ui.checkbox(
                    &mut draft.plugins.susie64.enable,
                    self.text(UiTextKey::Enable),
                );
                ui.horizontal(|ui| {
                    ui.label("priority");
                    ui.add(
                        egui::DragValue::new(&mut draft.plugins.susie64.priority)
                            .range(-1000..=1000)
                            .speed(10.0),
                    );
                });
                ui.label(self.text(UiTextKey::SearchPath));
                if ui
                    .text_edit_singleline(&mut draft_state.susie64_search_paths_input)
                    .changed()
                {
                    draft.plugins.susie64.search_path =
                        parse_search_paths(&draft_state.susie64_search_paths_input);
                }
                if ui.button(self.text(UiTextKey::Browse)).clicked() {
                    if let Some(path) = pick_save_directory() {
                        draft.plugins.susie64.search_path = vec![path];
                        draft_state.susie64_search_paths_input =
                            join_search_paths(&draft.plugins.susie64.search_path);
                    }
                }
                if ui.button(self.text(UiTextKey::LoadModules)).clicked() {
                    draft.plugins.susie64.modules =
                        discover_plugin_modules("susie64", &draft.plugins.susie64);
                }
                ui.label(format!(
                    "{}: {}",
                    self.text(UiTextKey::Modules),
                    draft.plugins.susie64.modules.len()
                ));

                ui.separator();
                ui.heading("system");
                ui.checkbox(
                    &mut draft.plugins.system.enable,
                    self.text(UiTextKey::Enable),
                );
                ui.horizontal(|ui| {
                    ui.label("priority");
                    ui.add(
                        egui::DragValue::new(&mut draft.plugins.system.priority)
                            .range(-1000..=1000)
                            .speed(10.0),
                    );
                });
                ui.label(self.text(UiTextKey::SearchPathOsApi));
                ui.label(format!(
                    "{}: {}",
                    self.text(UiTextKey::Modules),
                    draft.plugins.system.modules.len()
                ));
            }

            ui.separator();
            ui.heading("ffmpeg");
            ui.checkbox(
                &mut draft.plugins.ffmpeg.enable,
                self.text(UiTextKey::Enable),
            );
            ui.horizontal(|ui| {
                ui.label("priority");
                ui.add(
                    egui::DragValue::new(&mut draft.plugins.ffmpeg.priority)
                        .range(-1000..=1000)
                        .speed(10.0),
                );
            });
            ui.label(self.text(UiTextKey::SearchPath));
            if ui
                .text_edit_singleline(&mut draft_state.ffmpeg_search_paths_input)
                .changed()
            {
                draft.plugins.ffmpeg.search_path =
                    parse_search_paths(&draft_state.ffmpeg_search_paths_input);
            }
            if ui.button(self.text(UiTextKey::Browse)).clicked() {
                if let Some(path) = pick_save_directory() {
                    draft.plugins.ffmpeg.search_path = vec![path];
                    draft_state.ffmpeg_search_paths_input =
                        join_search_paths(&draft.plugins.ffmpeg.search_path);
                }
            }
            if ui.button(self.text(UiTextKey::LoadModules)).clicked() {
                draft.plugins.ffmpeg.modules =
                    discover_plugin_modules("ffmpeg", &draft.plugins.ffmpeg);
            }
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::Modules),
                draft.plugins.ffmpeg.modules.len()
            ));
        });
    }

    fn settings_input_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        style::settings_card(ui, |ui| {
            let japanese = self.applied_locale.starts_with("ja");
            ui.heading(if japanese {
                "タッチ操作"
            } else {
                "Touch controls"
            });
            touch_action_combo(
                ui,
                self,
                if japanese {
                    "左スワイプ"
                } else {
                    "Swipe left"
                },
                "touch_swipe_left",
                &mut draft.input.touch.swipe_left,
            );
            touch_action_combo(
                ui,
                self,
                if japanese {
                    "右スワイプ"
                } else {
                    "Swipe right"
                },
                "touch_swipe_right",
                &mut draft.input.touch.swipe_right,
            );
            touch_action_combo(
                ui,
                self,
                if japanese {
                    "ダブルタップ"
                } else {
                    "Double tap"
                },
                "touch_double_tap",
                &mut draft.input.touch.double_tap,
            );
            touch_action_combo(
                ui,
                self,
                if japanese { "長押し" } else { "Long press" },
                "touch_long_press",
                &mut draft.input.touch.long_press,
            );
            ui.checkbox(
                &mut draft.input.touch.pinch_zoom,
                if japanese {
                    "ピンチで拡大・縮小"
                } else {
                    "Pinch to zoom"
                },
            );
        });
        ui.add_space(8.0);
        style::settings_card(ui, |ui| {
            ui.checkbox(
                &mut draft.input.replace_default_keymap,
                self.text(UiTextKey::ReplaceDefaultKeyBindings),
            );
            ui.label(self.text(UiTextKey::InputBeginnerModeHelp));
            ui.label(self.text(UiTextKey::InputKeyboardOnlyNotice));

            ui.horizontal_wrapped(|ui| {
                if style::button(
                    ui,
                    style::ButtonKind::Primary,
                    self.text(UiTextKey::AddBinding),
                )
                .clicked()
                {
                    draft_state.key_mapping_rows.insert(
                        0,
                        KeyMappingRowDraft {
                            binding: KeyBinding::new(""),
                            action: ViewerAction::NextImage,
                        },
                    );
                }
                if style::button(
                    ui,
                    style::ButtonKind::Secondary,
                    self.text(UiTextKey::LoadCurrentCustomBindings),
                )
                .clicked()
                {
                    draft_state.key_mapping_rows = key_mapping_rows_from_map(&self.keymap);
                }
                if style::button(
                    ui,
                    style::ButtonKind::Ghost,
                    self.text(UiTextKey::ResetToDefaultBindings),
                )
                .clicked()
                {
                    draft.input.key_mapping.clear();
                    draft.input.replace_default_keymap = false;
                    let defaults = default_key_mapping();
                    draft_state.key_mapping_rows = key_mapping_rows_from_map(&defaults);
                    draft_state.key_mapping_error = None;
                }
            });

            ui.separator();
            let mut remove_index = None;
            let duplicate_rows = duplicate_binding_row_indices(&draft_state.key_mapping_rows);
            if input_bindings_layout_uses_cards(ui.available_width()) {
                for (index, row) in draft_state.key_mapping_rows.iter_mut().enumerate() {
                    if input_binding_card_ui(ui, self, index, row, duplicate_rows.contains(&index))
                    {
                        remove_index = Some(index);
                    }
                    ui.add_space(6.0);
                }
            } else {
                egui::ScrollArea::horizontal()
                    .id_salt("input_bindings_scroll")
                    .auto_shrink([false, false])
                    .max_height(320.0)
                    .show(ui, |ui| {
                        ui.set_min_width(input_bindings_table_width());
                        input_bindings_header_ui(ui, self);

                        for (index, row) in draft_state.key_mapping_rows.iter_mut().enumerate() {
                            let reserved_row = is_reserved_binding(&row.binding);
                            let row_height = ui.spacing().interact_size.y;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = INPUT_COLUMN_SPACING;
                                ui.allocate_ui_with_layout(
                                    egui::vec2(INPUT_ACTION_FIELD_WIDTH, row_height),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.add_enabled_ui(!reserved_row, |ui| {
                                            ui.set_width(INPUT_ACTION_FIELD_WIDTH);
                                            egui::ComboBox::from_id_salt(("input_action", index))
                                                .width(INPUT_ACTION_FIELD_WIDTH)
                                                .selected_text(viewer_action_label(
                                                    self, row.action,
                                                ))
                                                .show_ui(ui, |ui| {
                                                    for action in ViewerAction::all() {
                                                        ui.selectable_value(
                                                            &mut row.action,
                                                            *action,
                                                            viewer_action_label(self, *action),
                                                        );
                                                    }
                                                });
                                        });
                                    },
                                );

                                let key_response = ui
                                    .add_enabled_ui(!reserved_row, |ui| {
                                        ui.add_sized(
                                            [INPUT_KEY_FIELD_WIDTH, row_height],
                                            egui::TextEdit::singleline(&mut row.binding.key)
                                                .desired_width(INPUT_KEY_FIELD_WIDTH)
                                                .hint_text(self.text(UiTextKey::PressKeyToAssign)),
                                        )
                                    })
                                    .inner;
                                if duplicate_rows.contains(&index) {
                                    let rect = key_response.rect.expand(1.0);
                                    ui.painter().rect_stroke(
                                        rect,
                                        2.0,
                                        egui::Stroke::new(1.0_f32, ui.visuals().warn_fg_color),
                                        egui::StrokeKind::Outside,
                                    );
                                }
                                if !reserved_row
                                    && key_response.has_focus()
                                    && !key_response.gained_focus()
                                {
                                    if let Some(pressed_key_name) =
                                        capture_pressed_key_name(ui.ctx())
                                    {
                                        if !is_pointer_binding_name(&pressed_key_name)
                                            || key_response.hovered()
                                        {
                                            let candidate = KeyBinding {
                                                key: pressed_key_name.clone(),
                                                ..row.binding.clone()
                                            };
                                            if !is_reserved_binding(&candidate) {
                                                row.binding.key = pressed_key_name;
                                            }
                                        }
                                    }
                                }

                                modifier_checkbox_ui(ui, !reserved_row, &mut row.binding.ctrl);
                                modifier_checkbox_ui(ui, !reserved_row, &mut row.binding.alt);
                                modifier_checkbox_ui(ui, !reserved_row, &mut row.binding.shift);

                                if reserved_row {
                                    ui.add_sized(
                                        [INPUT_REMOVE_FIELD_WIDTH, row_height],
                                        egui::Button::new(self.text(UiTextKey::Remove)),
                                    );
                                } else if ui
                                    .add_sized(
                                        [INPUT_REMOVE_FIELD_WIDTH, row_height],
                                        egui::Button::new(self.text(UiTextKey::Remove)),
                                    )
                                    .clicked()
                                {
                                    remove_index = Some(index);
                                }
                            });

                            if reserved_row {
                                ui.horizontal(|ui| {
                                    ui.add_space(
                                        INPUT_ACTION_FIELD_WIDTH
                                            + INPUT_COLUMN_SPACING
                                            + INPUT_KEY_FIELD_WIDTH
                                            + INPUT_COLUMN_SPACING,
                                    );
                                    ui.colored_label(
                                        ui.visuals().warn_fg_color,
                                        self.text(UiTextKey::ReservedKeyWarning),
                                    );
                                });
                            }
                            ui.add_space(2.0);
                        }
                    });
            }
            if let Some(index) = remove_index {
                draft_state.key_mapping_rows.remove(index);
            }

            let (map, warning) = keymap_from_rows(&draft_state.key_mapping_rows, &duplicate_rows);
            let defaults = default_key_mapping();
            if draft.input.replace_default_keymap {
                draft.input.key_mapping = map;
            } else if map == defaults {
                draft.input.key_mapping.clear();
                draft.input.replace_default_keymap = false;
            } else if can_encode_with_default_overlay(&map, &defaults) {
                draft.input.key_mapping = overlay_keymap_from_effective(&map, &defaults);
                draft.input.replace_default_keymap = false;
            } else {
                draft.input.key_mapping = map;
                draft.input.replace_default_keymap = true;
            }
            draft_state.key_mapping_error = warning;
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::CustomBindingsCount),
                draft_state.key_mapping_rows.len()
            ));
            if let Some(warning) = draft_state.key_mapping_error.as_ref() {
                let _ = warning;
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    self.text(UiTextKey::DuplicateBindingWarning),
                );
            }
        });
    }

    fn settings_resources_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        style::settings_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::Locale));
                ui.text_edit_singleline(&mut draft_state.resource_locale_input);
                if ui.button(self.text(UiTextKey::Auto)).clicked() {
                    draft_state.resource_locale_input = system_locale().unwrap_or_default();
                }
            });
            let trimmed = draft_state.resource_locale_input.trim();
            draft.resources.locale = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };

            if !self.loaded_font_names.is_empty() {
                ui.label(format!(
                    "{}: {}",
                    self.text(UiTextKey::Fonts),
                    self.loaded_font_names.join(", ")
                ));
            }
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::FontSize));
                egui::ComboBox::from_id_salt("font_size")
                    .selected_text(font_size_label(draft.resources.font_size))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.resources.font_size,
                            FontSizePreset::Auto,
                            self.text(UiTextKey::Auto),
                        );
                        ui.selectable_value(&mut draft.resources.font_size, FontSizePreset::S, "S");
                        ui.selectable_value(&mut draft.resources.font_size, FontSizePreset::M, "M");
                        ui.selectable_value(&mut draft.resources.font_size, FontSizePreset::L, "L");
                        ui.selectable_value(
                            &mut draft.resources.font_size,
                            FontSizePreset::LL,
                            "LL",
                        );
                    });
            });
            ui.label(self.text(UiTextKey::SearchPath));
            if ui
                .text_edit_singleline(&mut draft_state.resource_font_paths_input)
                .changed()
            {
                draft.resources.font_paths =
                    parse_search_paths(&draft_state.resource_font_paths_input);
            }
            ui.separator();
            ui.label(self.text(UiTextKey::Workaround));
            ui.horizontal(|ui| {
                ui.label(format!("{} ZIP", self.text(UiTextKey::Archive)));
                ui.label(self.text(UiTextKey::ThresholdMb));
                ui.add(
                    egui::DragValue::new(&mut draft.runtime.workaround.archive.zip.threshold_mb)
                        .range(16..=16_384)
                        .speed(8.0),
                );
                ui.checkbox(
                    &mut draft.runtime.workaround.archive.zip.local_cache,
                    self.text(UiTextKey::LocalCache),
                );
            });
            ui.checkbox(
                &mut draft.runtime.workaround.thumbnail.suppress_large_files,
                self.text(UiTextKey::ThumbnailSuppression),
            );
        });
    }

    fn settings_render_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        normalize_draft_render_options(&mut draft.render);
        style::settings_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::ZoomMode));
                egui::ComboBox::from_id_salt("zoom_option")
                    .selected_text(zoom_option_label(
                        &self.applied_locale,
                        &draft.render.zoom_option,
                    ))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.render.zoom_option,
                            ZoomOption::None,
                            self.text(UiTextKey::None),
                        );
                        ui.selectable_value(
                            &mut draft.render.zoom_option,
                            ZoomOption::FitWidth,
                            self.text(UiTextKey::FitWidth),
                        );
                        ui.selectable_value(
                            &mut draft.render.zoom_option,
                            ZoomOption::FitHeight,
                            self.text(UiTextKey::FitHeight),
                        );
                        ui.selectable_value(
                            &mut draft.render.zoom_option,
                            ZoomOption::FitScreen,
                            self.text(UiTextKey::FitScreen),
                        );
                        ui.selectable_value(
                            &mut draft.render.zoom_option,
                            ZoomOption::FitScreenIncludeSmaller,
                            self.text(UiTextKey::FitScreenIncludeSmaller),
                        );
                        ui.selectable_value(
                            &mut draft.render.zoom_option,
                            ZoomOption::FitScreenOnlySmaller,
                            self.text(UiTextKey::FitScreenOnlySmaller),
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::ScaleMode));
                egui::ComboBox::from_id_salt("scale_mode")
                    .selected_text(match draft.render.scale_mode {
                        RenderScaleMode::FastGpu => self.text(UiTextKey::FastGpu),
                        RenderScaleMode::PreciseCpu => self.text(UiTextKey::PreciseCpu),
                    })
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_value(
                                &mut draft.render.scale_mode,
                                RenderScaleMode::FastGpu,
                                self.text(UiTextKey::FastGpu),
                            )
                            .changed()
                        {
                            normalize_draft_render_options(&mut draft.render);
                        }
                        ui.selectable_value(
                            &mut draft.render.scale_mode,
                            RenderScaleMode::PreciseCpu,
                            self.text(UiTextKey::PreciseCpu),
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::Resize));
                egui::ComboBox::from_id_salt("zoom_method")
                    .selected_text(interpolation_label(draft.render.zoom_method))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.render.zoom_method,
                            InterpolationAlgorithm::NearestNeighber,
                            self.text(UiTextKey::Nearest),
                        );
                        ui.selectable_value(
                            &mut draft.render.zoom_method,
                            InterpolationAlgorithm::Bilinear,
                            self.text(UiTextKey::Bilinear),
                        );
                        if matches!(draft.render.scale_mode, RenderScaleMode::PreciseCpu) {
                            ui.selectable_value(
                                &mut draft.render.zoom_method,
                                InterpolationAlgorithm::BicubicAlpha(None),
                                self.text(UiTextKey::Bicubic),
                            );
                            ui.selectable_value(
                                &mut draft.render.zoom_method,
                                InterpolationAlgorithm::Lanzcos3,
                                self.text(UiTextKey::Lanczos3),
                            );
                        }
                    });
            });
        });
    }

    fn settings_window_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        style::settings_card(ui, |ui| {
            ui.checkbox(
                &mut draft.window.fullscreen,
                self.text(UiTextKey::Fullscreen),
            );
            ui.checkbox(
                &mut draft.window.remember_size,
                self.text(UiTextKey::RememberSize),
            );
            ui.checkbox(
                &mut draft.window.remember_position,
                self.text(UiTextKey::RememberPosition),
            );
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::Theme));
                egui::ComboBox::from_id_salt("window_theme")
                    .selected_text(match draft.window.ui_theme {
                        WindowUiTheme::System => self.text(UiTextKey::System),
                        WindowUiTheme::Light => self.text(UiTextKey::Light),
                        WindowUiTheme::Dark => self.text(UiTextKey::Dark),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.window.ui_theme,
                            WindowUiTheme::System,
                            self.text(UiTextKey::System),
                        );
                        ui.selectable_value(
                            &mut draft.window.ui_theme,
                            WindowUiTheme::Light,
                            self.text(UiTextKey::Light),
                        );
                        ui.selectable_value(
                            &mut draft.window.ui_theme,
                            WindowUiTheme::Dark,
                            self.text(UiTextKey::Dark),
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::PaneSide));
                egui::ComboBox::from_id_salt("pane_side")
                    .selected_text(match draft.window.pane_side {
                        PaneSide::Left => self.text(UiTextKey::Left),
                        PaneSide::Right => self.text(UiTextKey::Right),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.window.pane_side,
                            PaneSide::Left,
                            self.text(UiTextKey::Left),
                        );
                        ui.selectable_value(
                            &mut draft.window.pane_side,
                            PaneSide::Right,
                            self.text(UiTextKey::Right),
                        );
                    });
            });
            match &mut draft.window.size {
                crate::ui::viewer::options::WindowSize::Relative(ratio) => {
                    ui.label(self.text(UiTextKey::WindowSizeRelative));
                    ui.add(egui::Slider::new(ratio, 0.2..=1.0).text("ratio"));
                    if ui.button(self.text(UiTextKey::UseExactSize)).clicked() {
                        draft.window.size = crate::ui::viewer::options::WindowSize::Exact {
                            width: self.last_viewport_size.x.max(320.0),
                            height: self.last_viewport_size.y.max(240.0),
                        };
                    }
                }
                crate::ui::viewer::options::WindowSize::Exact { width, height } => {
                    ui.label(self.text(UiTextKey::WindowSizeExact));
                    ui.add(egui::DragValue::new(width).speed(1.0).prefix("W "));
                    ui.add(egui::DragValue::new(height).speed(1.0).prefix("H "));
                    if ui.button(self.text(UiTextKey::UseRelativeSize)).clicked() {
                        draft.window.size = crate::ui::viewer::options::WindowSize::Relative(0.8);
                    }
                }
            }
        });
    }

    fn settings_navigation_tab(&mut self, ui: &mut egui::Ui, draft_state: &mut SettingsDraftState) {
        let draft = &mut draft_state.config;
        style::settings_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::EndOfFolder));
                egui::ComboBox::from_id_salt("end_of_folder")
                    .selected_text(end_of_folder_label(
                        &self.applied_locale,
                        draft.navigation.end_of_folder,
                    ))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.navigation.end_of_folder,
                            EndOfFolderOption::Stop,
                            self.text(UiTextKey::Stop),
                        );
                        ui.selectable_value(
                            &mut draft.navigation.end_of_folder,
                            EndOfFolderOption::Loop,
                            self.text(UiTextKey::Loop),
                        );
                        ui.selectable_value(
                            &mut draft.navigation.end_of_folder,
                            EndOfFolderOption::Next,
                            self.text(UiTextKey::Next),
                        );
                        ui.selectable_value(
                            &mut draft.navigation.end_of_folder,
                            EndOfFolderOption::Recursive,
                            self.text(UiTextKey::Recursive),
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::FolderRefresh));
                egui::ComboBox::from_id_salt("folder_refresh")
                    .selected_text(folder_refresh_label(self, draft.filesystem.folder_refresh))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut draft.filesystem.folder_refresh,
                            FolderRefreshMode::Manual,
                            self.text(UiTextKey::Manual),
                        );
                        ui.selectable_value(
                            &mut draft.filesystem.folder_refresh,
                            FolderRefreshMode::Auto,
                            self.text(UiTextKey::Auto),
                        );
                    });
            });
            ui.separator();
            ui.label(self.text(UiTextKey::FileActionDefaults));
            ui.label(self.text(UiTextKey::MoveDestinationFolders));
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::MoveFolder1));
                if ui
                    .text_edit_singleline(&mut draft_state.move_folder1_input)
                    .changed()
                {
                    draft.file_action.move_folder1 =
                        parse_optional_path(&draft_state.move_folder1_input);
                }
                if ui.button(self.text(UiTextKey::Browse)).clicked() {
                    if let Some(path) = pick_save_directory() {
                        draft.file_action.move_folder1 = Some(path);
                        draft_state.move_folder1_input = draft
                            .file_action
                            .move_folder1
                            .as_ref()
                            .map(|path| path.to_string_lossy().into_owned())
                            .unwrap_or_default();
                    }
                }
                if ui.button(self.text(UiTextKey::UseAsMove)).clicked() {
                    draft.file_action.set_move_folder1();
                }
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::MoveFolder2));
                if ui
                    .text_edit_singleline(&mut draft_state.move_folder2_input)
                    .changed()
                {
                    draft.file_action.move_folder2 =
                        parse_optional_path(&draft_state.move_folder2_input);
                }
                if ui.button(self.text(UiTextKey::Browse)).clicked() {
                    if let Some(path) = pick_save_directory() {
                        draft.file_action.move_folder2 = Some(path);
                        draft_state.move_folder2_input = draft
                            .file_action
                            .move_folder2
                            .as_ref()
                            .map(|path| path.to_string_lossy().into_owned())
                            .unwrap_or_default();
                    }
                }
                if ui.button(self.text(UiTextKey::UseAsMove)).clicked() {
                    draft.file_action.set_move_folder2();
                }
            });
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::ActiveMoveFolder),
                match draft.file_action.active_move_slot {
                    FileActionSlot::Folder1 => self.text(UiTextKey::Folder1),
                    FileActionSlot::Folder2 => self.text(UiTextKey::Folder2),
                }
            ));

            ui.add_space(6.0);
            ui.label(self.text(UiTextKey::CopyDestinationFolders));
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::CopyFolder1));
                if ui
                    .text_edit_singleline(&mut draft_state.copy_folder1_input)
                    .changed()
                {
                    draft.file_action.copy_folder1 =
                        parse_optional_path(&draft_state.copy_folder1_input);
                }
                if ui.button(self.text(UiTextKey::Browse)).clicked() {
                    if let Some(path) = pick_save_directory() {
                        draft.file_action.copy_folder1 = Some(path);
                        draft_state.copy_folder1_input = draft
                            .file_action
                            .copy_folder1
                            .as_ref()
                            .map(|path| path.to_string_lossy().into_owned())
                            .unwrap_or_default();
                    }
                }
                if ui.button(self.text(UiTextKey::UseAsCopy)).clicked() {
                    draft.file_action.set_copy_folder1();
                }
            });
            ui.horizontal(|ui| {
                ui.label(self.text(UiTextKey::CopyFolder2));
                if ui
                    .text_edit_singleline(&mut draft_state.copy_folder2_input)
                    .changed()
                {
                    draft.file_action.copy_folder2 =
                        parse_optional_path(&draft_state.copy_folder2_input);
                }
                if ui.button(self.text(UiTextKey::Browse)).clicked() {
                    if let Some(path) = pick_save_directory() {
                        draft.file_action.copy_folder2 = Some(path);
                        draft_state.copy_folder2_input = draft
                            .file_action
                            .copy_folder2
                            .as_ref()
                            .map(|path| path.to_string_lossy().into_owned())
                            .unwrap_or_default();
                    }
                }
                if ui.button(self.text(UiTextKey::UseAsCopy)).clicked() {
                    draft.file_action.set_copy_folder2();
                }
            });
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::ActiveCopyFolder),
                match draft.file_action.active_copy_slot {
                    FileActionSlot::Folder1 => self.text(UiTextKey::Folder1),
                    FileActionSlot::Folder2 => self.text(UiTextKey::Folder2),
                }
            ));

            let remember_changed = ui
                .checkbox(
                    &mut draft.storage.path_record,
                    self.text(UiTextKey::RememberSavePath),
                )
                .changed();
            if remember_changed && draft.storage.path_record && draft.storage.path.is_none() {
                draft.storage.path = self
                    .save_dialog
                    .output_dir
                    .clone()
                    .or_else(default_download_dir)
                    .or_else(|| self.current_path.parent().map(|path| path.to_path_buf()));
            }
        });
    }

    fn settings_system_tab(&mut self, ui: &mut egui::Ui) {
        style::settings_card(ui, |ui| {
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::ProgramName),
                crate::get_program_name()
            ));
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::Version),
                crate::get_version()
            ));
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::Author),
                crate::get_author()
            ));
            ui.label(format!(
                "{}: {}",
                self.text(UiTextKey::Copyright),
                crate::get_copyright()
            ));
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.button(self.text(UiTextKey::RegisterSystem)).clicked() {
                    match std::env::current_exe()
                        .ok()
                        .and_then(|exe| register_system_file_associations(&exe).ok())
                    {
                        Some(()) => {
                            self.open_dialog_with_title_key(
                                UiTextKey::Settings,
                                self.text(UiTextKey::RegisteredFileAssociations).to_string(),
                            );
                        }
                        None => {
                            self.open_dialog_with_title_key(
                                UiTextKey::Settings,
                                self.text(UiTextKey::FailedFileAssociations).to_string(),
                            );
                        }
                    }
                }
                if ui.button(self.text(UiTextKey::CleanSystem)).clicked() {
                    match clean_system_integration() {
                        Ok(()) => {
                            self.open_dialog_with_title_key(
                                UiTextKey::Settings,
                                self.text(UiTextKey::CleanedSystemIntegration).to_string(),
                            );
                        }
                        Err(err) => {
                            self.open_dialog_with_title_key(UiTextKey::Settings, err.to_string());
                        }
                    }
                }
            });
        });
    }

    fn finish_settings_apply(
        &mut self,
        ctx: &egui::Context,
        previous: AppConfig,
        initial_live_plugins: crate::dependent::plugins::PluginConfig,
    ) {
        if self.window_options.ui_theme != previous.window.ui_theme {
            self.apply_window_theme(ctx);
        }
        if self.window_options.fullscreen != previous.window.fullscreen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                self.window_options.fullscreen,
            ));
        }
        if self.window_options.pane_side != previous.window.pane_side {
            self.refresh_current_filer_directory();
        }
        if self.navigation_sort != previous.navigation.sort {
            self.respawn_filesystem_worker();
            self.refresh_current_filer_directory();
        }
        if self.filesystem_options.folder_refresh != previous.filesystem.folder_refresh {
            self.last_auto_refresh_signature = None;
        }
        if self.render_options.zoom_option != previous.render.zoom_option {
            self.pending_fit_recalc = true;
        }
        if self.render_options.scale_mode != previous.render.scale_mode
            || self.render_options.zoom_method != previous.render.zoom_method
        {
            let _ = self.request_resize_current();
        }
        if self.options.grayscale != previous.viewer.grayscale {
            self.invalidate_preload();
            self.upload_current_frame();
        }
        if self.resources.locale != previous.resources.locale
            || self.resources.font_size != previous.resources.font_size
            || self.resources.font_paths != previous.resources.font_paths
        {
            let applied = apply_resources(ctx, &self.resources);
            self.applied_locale = applied.locale;
            self.loaded_font_names = applied.loaded_fonts;
        }
        if self.runtime.workaround.archive.zip.threshold_mb
            != previous.runtime.workaround.archive.zip.threshold_mb
            || self.runtime.workaround.archive.zip.local_cache
                != previous.runtime.workaround.archive.zip.local_cache
        {
            set_archive_zip_workaround(self.runtime.workaround.archive.zip.clone());
        }
        if self.runtime.workaround.thumbnail.suppress_large_files
            != previous.runtime.workaround.thumbnail.suppress_large_files
        {
            set_thumbnail_workaround(self.runtime.workaround.thumbnail.clone());
        }
        if self.plugins != previous.plugins {
            set_runtime_plugin_config(self.plugins.clone());
        }
        if self.plugins != initial_live_plugins {
            self.show_restart_prompt = true;
        }
    }

    pub(crate) fn restore_config(&mut self, config: AppConfig, ctx: &egui::Context) {
        self.options = config.viewer;
        self.window_options = config.window;
        self.render_options = config.render;
        self.resources = config.resources;
        self.plugins = config.plugins;
        self.filesystem_options = config.filesystem;
        self.storage = config.storage;
        self.runtime = config.runtime;
        self.file_action = config.file_action;
        self.input_options = config.input;
        self.keymap = self.input_options.merged_with_defaults();
        self.end_of_folder = config.navigation.end_of_folder;
        self.navigation_sort = config.navigation.sort;
        self.normalize_render_options();
        self.save_dialog.output_dir = self
            .storage
            .path
            .clone()
            .or_else(default_download_dir)
            .or_else(|| self.current_path.parent().map(|path| path.to_path_buf()));
        self.susie64_search_paths_input = join_search_paths(&self.plugins.susie64.search_path);
        self.system_search_paths_input = join_search_paths(&self.plugins.system.search_path);
        self.ffmpeg_search_paths_input = join_search_paths(&self.plugins.ffmpeg.search_path);
        self.resource_locale_input = self.resources.locale.clone().unwrap_or_default();
        self.resource_font_paths_input = join_search_paths(&self.resources.font_paths);
        let _ = ctx;
        self.pending_fit_recalc = true;
    }

    pub(crate) fn restart_prompt_ui(&mut self, ctx: &egui::Context) {
        if !self.show_restart_prompt {
            return;
        }

        let mut open = self.show_restart_prompt;
        let mut close_requested = false;
        egui::Window::new(self.text(UiTextKey::RestartRecommended))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .frame(style::dialog_frame(ctx))
            .show(ctx, |ui| {
                ui.label(self.text(UiTextKey::RestartToApplyPluginChanges));
                if style::button(ui, style::ButtonKind::Primary, self.text(UiTextKey::Close))
                    .clicked()
                {
                    close_requested = true;
                }
            });
        if close_requested {
            open = false;
        }
        self.show_restart_prompt = open;
    }

    pub(crate) fn current_config(&self) -> AppConfig {
        AppConfig {
            viewer: self.options.clone(),
            window: self.window_options.clone(),
            render: self.render_options.clone(),
            plugins: self.plugins.clone(),
            filesystem: self.filesystem_options.clone(),
            storage: self.storage.clone(),
            runtime: self.runtime.clone(),
            file_action: self.file_action.clone(),
            input: self.input_options.clone(),
            resources: self.resources.clone(),
            navigation: NavigationOptions {
                end_of_folder: self.end_of_folder,
                sort: self.navigation_sort,
            },
        }
    }
}

fn settings_dialog_default_size(content: egui::Rect, _tab: SettingsTab) -> egui::Vec2 {
    let width = SETTINGS_DEFAULT_WIDTH.min((content.width() - 32.0).max(1.0));
    let height = SETTINGS_DEFAULT_HEIGHT.min((content.height() - 32.0).max(SETTINGS_MIN_HEIGHT));
    egui::vec2(width, height)
}

fn settings_dialog_min_width(content: egui::Rect, _tab: SettingsTab) -> f32 {
    SETTINGS_MIN_WIDTH.min(content.width().max(1.0))
}

fn input_bindings_table_width() -> f32 {
    INPUT_ACTION_FIELD_WIDTH
        + INPUT_KEY_FIELD_WIDTH
        + INPUT_MODIFIER_FIELD_WIDTH * 3.0
        + INPUT_REMOVE_FIELD_WIDTH
        + INPUT_COLUMN_SPACING * 5.0
}

fn input_bindings_header_ui(ui: &mut egui::Ui, viewer: &ViewerApp) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = INPUT_COLUMN_SPACING;
        ui.add_sized(
            [INPUT_ACTION_FIELD_WIDTH, ui.spacing().interact_size.y],
            egui::Label::new(egui::RichText::new(viewer.text(UiTextKey::FunctionLabel)).strong()),
        );
        ui.add_sized(
            [INPUT_KEY_FIELD_WIDTH, ui.spacing().interact_size.y],
            egui::Label::new(egui::RichText::new(viewer.text(UiTextKey::KeyCaptureLabel)).strong()),
        );
        ui.add_sized(
            [INPUT_MODIFIER_FIELD_WIDTH, ui.spacing().interact_size.y],
            egui::Label::new(egui::RichText::new(viewer.text(UiTextKey::CtrlLabel)).strong()),
        );
        ui.add_sized(
            [INPUT_MODIFIER_FIELD_WIDTH, ui.spacing().interact_size.y],
            egui::Label::new(egui::RichText::new(viewer.text(UiTextKey::AltLabel)).strong()),
        );
        ui.add_sized(
            [INPUT_MODIFIER_FIELD_WIDTH, ui.spacing().interact_size.y],
            egui::Label::new(egui::RichText::new(viewer.text(UiTextKey::ShiftLabel)).strong()),
        );
        ui.add_sized(
            [INPUT_REMOVE_FIELD_WIDTH, ui.spacing().interact_size.y],
            egui::Label::new(""),
        );
    });
}

fn input_binding_card_ui(
    ui: &mut egui::Ui,
    viewer: &ViewerApp,
    index: usize,
    row: &mut KeyMappingRowDraft,
    duplicate: bool,
) -> bool {
    let reserved_row = is_reserved_binding(&row.binding);
    let mut remove_requested = false;
    style::panel_frame(ui).show(ui, |ui| {
        ui.add_enabled_ui(!reserved_row, |ui| {
            egui::ComboBox::from_id_salt(("input_action_card", index))
                .width(ui.available_width())
                .selected_text(viewer_action_label(viewer, row.action))
                .show_ui(ui, |ui| {
                    for action in ViewerAction::all() {
                        ui.selectable_value(
                            &mut row.action,
                            *action,
                            viewer_action_label(viewer, *action),
                        );
                    }
                });
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let key_response = ui
                .add_enabled_ui(!reserved_row, |ui| {
                    ui.add_sized(
                        [
                            INPUT_KEY_FIELD_WIDTH.min(ui.available_width()),
                            style::CONTROL_HEIGHT,
                        ],
                        egui::TextEdit::singleline(&mut row.binding.key)
                            .desired_width(INPUT_KEY_FIELD_WIDTH)
                            .hint_text(viewer.text(UiTextKey::PressKeyToAssign)),
                    )
                })
                .inner;
            if duplicate {
                ui.painter().rect_stroke(
                    key_response.rect.expand(1.0),
                    2.0,
                    egui::Stroke::new(1.0_f32, ui.visuals().warn_fg_color),
                    egui::StrokeKind::Outside,
                );
            }
            if !reserved_row && key_response.has_focus() && !key_response.gained_focus() {
                if let Some(pressed_key_name) = capture_pressed_key_name(ui.ctx()) {
                    if !is_pointer_binding_name(&pressed_key_name) || key_response.hovered() {
                        let candidate = KeyBinding {
                            key: pressed_key_name.clone(),
                            ..row.binding.clone()
                        };
                        if !is_reserved_binding(&candidate) {
                            row.binding.key = pressed_key_name;
                        }
                    }
                }
            }
            ui.add_enabled_ui(!reserved_row, |ui| {
                ui.checkbox(&mut row.binding.ctrl, viewer.text(UiTextKey::CtrlLabel));
                ui.checkbox(&mut row.binding.alt, viewer.text(UiTextKey::AltLabel));
                ui.checkbox(&mut row.binding.shift, viewer.text(UiTextKey::ShiftLabel));
            });
            if reserved_row {
                ui.label(
                    egui::RichText::new(viewer.text(UiTextKey::ReservedKeyWarning))
                        .color(ui.visuals().warn_fg_color),
                );
            } else if style::button(
                ui,
                style::ButtonKind::Danger,
                viewer.text(UiTextKey::Remove),
            )
            .clicked()
            {
                remove_requested = true;
            }
        });
    });
    remove_requested
}

fn modifier_checkbox_ui(ui: &mut egui::Ui, enabled: bool, value: &mut bool) {
    let cell_size = egui::vec2(INPUT_MODIFIER_FIELD_WIDTH, ui.spacing().interact_size.y);
    let checkbox_size = ui.spacing().interact_size;
    ui.add_enabled_ui(enabled, |ui| {
        let (cell_rect, _) = ui.allocate_exact_size(cell_size, egui::Sense::hover());
        let checkbox_rect = centered_cell_rect(cell_rect, checkbox_size);
        ui.put(checkbox_rect, egui::Checkbox::without_text(value));
    });
}

fn centered_cell_rect(cell_rect: egui::Rect, content_size: egui::Vec2) -> egui::Rect {
    egui::Rect::from_center_size(cell_rect.center(), content_size)
}

fn keymap_from_rows(
    rows: &[KeyMappingRowDraft],
    duplicate_rows: &HashSet<usize>,
) -> (HashMap<KeyBinding, ViewerAction>, Option<String>) {
    let mut parsed = HashMap::new();
    for row in rows {
        if row.binding.key.trim().is_empty() {
            continue;
        }
        let binding = canonical_key_binding(&row.binding);
        if is_reserved_binding(&binding) {
            continue;
        }
        parsed.insert(binding, row.action);
    }
    let warning = (!duplicate_rows.is_empty())
        .then(|| format!("{} duplicate binding(s) detected", duplicate_rows.len()));
    (parsed, warning)
}

fn parse_optional_path(input: &str) -> Option<std::path::PathBuf> {
    let trimmed = input.trim();
    (!trimmed.is_empty()).then(|| std::path::PathBuf::from(trimmed))
}

fn can_encode_with_default_overlay(
    effective: &HashMap<KeyBinding, ViewerAction>,
    defaults: &HashMap<KeyBinding, ViewerAction>,
) -> bool {
    defaults
        .keys()
        .all(|binding| effective.contains_key(binding))
}

fn overlay_keymap_from_effective(
    effective: &HashMap<KeyBinding, ViewerAction>,
    defaults: &HashMap<KeyBinding, ViewerAction>,
) -> HashMap<KeyBinding, ViewerAction> {
    let mut overlay = HashMap::new();
    for (binding, action) in effective {
        match defaults.get(binding) {
            Some(default_action) if default_action == action => {}
            _ => {
                overlay.insert(binding.clone(), *action);
            }
        }
    }
    overlay
}

fn duplicate_binding_row_indices(rows: &[KeyMappingRowDraft]) -> HashSet<usize> {
    let mut first_by_binding: HashMap<KeyBinding, usize> = HashMap::new();
    let mut duplicates = HashSet::new();
    for (index, row) in rows.iter().enumerate() {
        if row.binding.key.trim().is_empty() {
            continue;
        }
        let binding = canonical_key_binding(&row.binding);
        if let Some(first) = first_by_binding.get(&binding) {
            duplicates.insert(*first);
            duplicates.insert(index);
        } else {
            first_by_binding.insert(binding, index);
        }
    }
    duplicates
}

fn canonical_key_binding(binding: &KeyBinding) -> KeyBinding {
    KeyBinding {
        key: canonical_key_binding_name(&binding.key),
        ctrl: binding.ctrl,
        alt: binding.alt,
        shift: binding.shift,
    }
}

fn is_reserved_binding(binding: &KeyBinding) -> bool {
    // F1 = Help (hard-coded)
    if binding.key.eq_ignore_ascii_case("F1") && !binding.ctrl && !binding.alt && !binding.shift {
        return true;
    }
    // F5 = Reload (hard-coded)
    if binding.key.eq_ignore_ascii_case("F5") && !binding.ctrl && !binding.alt && !binding.shift {
        return true;
    }
    // Alt+F4 = OS close (hard-coded)
    if binding.key.eq_ignore_ascii_case("F4") && binding.alt && !binding.ctrl && !binding.shift {
        return true;
    }
    false
}

fn viewer_action_label(viewer: &ViewerApp, action: ViewerAction) -> &'static str {
    match action {
        ViewerAction::ZoomIn => viewer.text(UiTextKey::ZoomInAction),
        ViewerAction::ZoomOut => viewer.text(UiTextKey::ZoomOutAction),
        ViewerAction::ZoomReset => viewer.text(UiTextKey::ZoomResetAction),
        ViewerAction::ZoomToggle => viewer.text(UiTextKey::ZoomToggleAction),
        ViewerAction::ToggleFitMode => viewer.text(UiTextKey::ZoomToggleAction),
        ViewerAction::ToggleFullscreen => viewer.text(UiTextKey::Fullscreen),
        ViewerAction::Reload => viewer.text(UiTextKey::ReloadAction),
        ViewerAction::NextImage => viewer.text(UiTextKey::NextImageAction),
        ViewerAction::PrevImage => viewer.text(UiTextKey::PreviousImageAction),
        ViewerAction::FirstImage => viewer.text(UiTextKey::FirstImageAction),
        ViewerAction::LastImage => viewer.text(UiTextKey::LastImageAction),
        ViewerAction::ToggleAnimation => viewer.text(UiTextKey::ToggleAnimationAction),
        ViewerAction::ToggleGrayscale => viewer.text(UiTextKey::ToggleGrayscaleAction),
        ViewerAction::ToggleMangaMode => viewer.text(UiTextKey::ToggleManga),
        ViewerAction::ToggleSettings => viewer.text(UiTextKey::ToggleSettings),
        ViewerAction::ToggleFiler => viewer.text(UiTextKey::ToggleFiler),
        ViewerAction::ToggleSubfiler => viewer.text(UiTextKey::ToggleSubfilerAction),
        ViewerAction::OpenContextMenu => viewer.text(UiTextKey::Menu),
        ViewerAction::SaveAs => viewer.text(UiTextKey::SaveAs),
        ViewerAction::MoveFile => viewer.text(UiTextKey::MoveFileAction),
        ViewerAction::CopyFile => viewer.text(UiTextKey::CopyFileAction),
        ViewerAction::DeleteFile => viewer.text(UiTextKey::DeleteFileAction),
        ViewerAction::RenameFile => viewer.text(UiTextKey::RenameFileAction),
        ViewerAction::SetMoveFolder1 => viewer.text(UiTextKey::SetMoveFolder1Action),
        ViewerAction::SetMoveFolder2 => viewer.text(UiTextKey::SetMoveFolder2Action),
        ViewerAction::SetCopyFolder1 => viewer.text(UiTextKey::SetCopyFolder1Action),
        ViewerAction::SetCopyFolder2 => viewer.text(UiTextKey::SetCopyFolder2Action),
    }
}

fn touch_action_combo(
    ui: &mut egui::Ui,
    viewer: &ViewerApp,
    label: &str,
    id: &'static str,
    value: &mut Option<ViewerAction>,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        let selected = value
            .map(|action| viewer_action_label(viewer, action))
            .unwrap_or(if viewer.applied_locale.starts_with("ja") {
                "無効"
            } else {
                "Disabled"
            });
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    value,
                    None,
                    if viewer.applied_locale.starts_with("ja") {
                        "無効"
                    } else {
                        "Disabled"
                    },
                );
                for action in ViewerAction::all() {
                    ui.selectable_value(value, Some(*action), viewer_action_label(viewer, *action));
                }
            });
    });
}

fn capture_pressed_key_name(ctx: &egui::Context) -> Option<String> {
    ctx.input(|i| {
        i.events.iter().rev().find_map(|event| match event {
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                ..
            } => Some(key_event_binding_name(*key)),
            egui::Event::PointerButton {
                button,
                pressed: true,
                ..
            } => Some(pointer_button_binding_name(*button).to_string()),
            egui::Event::MouseWheel { delta, .. } if delta.y < 0.0 => {
                Some(MOUSE_WHEEL_UP_BINDING.to_string())
            }
            egui::Event::MouseWheel { delta, .. } if delta.y > 0.0 => {
                Some(MOUSE_WHEEL_DOWN_BINDING.to_string())
            }
            _ => None,
        })
    })
}

#[cfg(test)]
#[path = "../../../../tests/support/src/ui/menu/config/mod_tests.rs"]
mod tests;

fn end_of_folder_label(locale: &str, option: EndOfFolderOption) -> &'static str {
    match option {
        EndOfFolderOption::Stop => crate::ui::i18n::tr(locale, UiTextKey::Stop),
        EndOfFolderOption::Next => crate::ui::i18n::tr(locale, UiTextKey::Next),
        EndOfFolderOption::Loop => crate::ui::i18n::tr(locale, UiTextKey::Loop),
        EndOfFolderOption::Recursive => crate::ui::i18n::tr(locale, UiTextKey::Recursive),
    }
}

fn folder_refresh_label(viewer: &ViewerApp, mode: FolderRefreshMode) -> &'static str {
    match mode {
        FolderRefreshMode::Manual => viewer.text(UiTextKey::Manual),
        FolderRefreshMode::Auto => viewer.text(UiTextKey::Auto),
    }
}

fn transition_effect_label(viewer: &ViewerApp, effect: TransitionEffect) -> &'static str {
    match effect {
        TransitionEffect::None => viewer.text(UiTextKey::None),
        TransitionEffect::Fade => viewer.text(UiTextKey::Fade),
        TransitionEffect::SlideRightToLeft => viewer.text(UiTextKey::SlideRightToLeft),
        TransitionEffect::SlideLeftToRight => viewer.text(UiTextKey::SlideLeftToRight),
        TransitionEffect::SlideTopToBottom => viewer.text(UiTextKey::SlideTopToBottom),
        TransitionEffect::SlideBottomToTop => viewer.text(UiTextKey::SlideBottomToTop),
        TransitionEffect::SpiralWipeIn => viewer.text(UiTextKey::SpiralWipeIn),
        TransitionEffect::SpiralWipeOut => viewer.text(UiTextKey::SpiralWipeOut),
    }
}

fn zoom_option_label(locale: &str, option: &ZoomOption) -> &'static str {
    match option {
        ZoomOption::None => crate::ui::i18n::tr(locale, UiTextKey::None),
        ZoomOption::FitWidth => crate::ui::i18n::tr(locale, UiTextKey::FitWidth),
        ZoomOption::FitHeight => crate::ui::i18n::tr(locale, UiTextKey::FitHeight),
        ZoomOption::FitScreen => crate::ui::i18n::tr(locale, UiTextKey::FitScreen),
        ZoomOption::FitScreenIncludeSmaller => {
            crate::ui::i18n::tr(locale, UiTextKey::FitScreenIncludeSmaller)
        }
        ZoomOption::FitScreenOnlySmaller => {
            crate::ui::i18n::tr(locale, UiTextKey::FitScreenOnlySmaller)
        }
    }
}

fn font_size_label(option: FontSizePreset) -> &'static str {
    match option {
        FontSizePreset::Auto => "Auto",
        FontSizePreset::S => "S",
        FontSizePreset::M => "M",
        FontSizePreset::L => "L",
        FontSizePreset::LL => "LL",
    }
}

fn normalize_draft_render_options(render: &mut crate::ui::viewer::options::RenderOptions) {
    if matches!(render.scale_mode, RenderScaleMode::FastGpu)
        && !matches!(
            render.zoom_method,
            InterpolationAlgorithm::NearestNeighber | InterpolationAlgorithm::Bilinear
        )
    {
        render.zoom_method = InterpolationAlgorithm::Bilinear;
    }
}
