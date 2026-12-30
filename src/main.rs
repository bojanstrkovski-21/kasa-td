mod crypto;
mod db;

use std::path::PathBuf;
use std::sync::Arc;

use chrono::NaiveDate;

use crate::crypto::FileKey;
use crate::db::{Book, Direction, NewEntry, format_den, format_number};

const NAVY: egui::Color32 = egui::Color32::from_rgb(20, 52, 92);
const BLUE: egui::Color32 = egui::Color32::from_rgb(32, 92, 152);
const GOLD: egui::Color32 = egui::Color32::from_rgb(226, 172, 52);
const PAGE: egui::Color32 = egui::Color32::from_rgb(243, 246, 250);
const CARD: egui::Color32 = egui::Color32::WHITE;
const LINE: egui::Color32 = egui::Color32::from_rgb(204, 214, 227);
const TEXT: egui::Color32 = egui::Color32::from_rgb(30, 38, 48);
const MUTED: egui::Color32 = egui::Color32::from_rgb(90, 106, 126);
const TINT: egui::Color32 = egui::Color32::from_rgb(232, 239, 248);

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([860.0, 520.0])
            .with_title("Благајна"),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Благајна",
        native_options,
        Box::new(|cc| {
            install_font(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(theme());
            cc.egui_ctx.all_styles_mut(|style| {
                style.spacing.item_spacing = egui::vec2(10.0, 8.0);
                style.spacing.button_padding = egui::vec2(12.0, 6.0);
                style.text_styles.insert(
                    egui::TextStyle::Body,
                    egui::FontId::new(15.0, egui::FontFamily::Proportional),
                );
                style.text_styles.insert(
                    egui::TextStyle::Button,
                    egui::FontId::new(15.0, egui::FontFamily::Proportional),
                );
                style.text_styles.insert(
                    egui::TextStyle::Heading,
                    egui::FontId::new(22.0, egui::FontFamily::Proportional),
                );
            });
            Ok(Box::new(BlagajnaApp::default()))
        }),
    )
}

fn theme() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = PAGE;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = CARD;
    visuals.faint_bg_color = TINT;
    visuals.override_text_color = Some(TEXT);
    visuals.error_fg_color = egui::Color32::from_rgb(176, 24, 32);
    visuals.selection.bg_fill = BLUE;
    visuals.selection.stroke = egui::Stroke::new(1.0, BLUE);
    visuals.hyperlink_color = BLUE;
    visuals.widgets.noninteractive.fg_stroke.color = TEXT;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
    visuals.widgets.inactive.bg_fill = CARD;
    visuals.widgets.inactive.weak_bg_fill = CARD;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, LINE);
    visuals.widgets.hovered.bg_fill = TINT;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, BLUE);
    visuals.widgets.active.bg_fill = BLUE;
    visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
    visuals.widgets.open.bg_fill = CARD;
    visuals
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(egui::Color32::WHITE).strong())
            .fill(BLUE)
            .corner_radius(6.0),
    )
}

fn quiet_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(NAVY))
            .fill(CARD)
            .stroke(egui::Stroke::new(1.0, LINE))
            .corner_radius(6.0),
    )
}

fn install_font(ctx: &egui::Context) {
    let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("segoe".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        if let Some(list) = fonts.families.get_mut(&family) {
            list.insert(0, "segoe".to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

struct BlagajnaApp {
    screen: Screen,
}

impl Default for BlagajnaApp {
    fn default() -> Self {
        Self {
            screen: Screen::Start(StartState::default()),
        }
    }
}

enum Screen {
    Start(StartState),
    Open(Session),
}

struct StartState {
    mode: StartMode,
    path: Option<PathBuf>,
    password: String,
    confirm: String,
    error: String,
}

impl Default for StartState {
    fn default() -> Self {
        Self {
            mode: StartMode::Choose,
            path: None,
            password: String::new(),
            confirm: String::new(),
            error: String::new(),
        }
    }
}

enum StartMode {
    Choose,
    Create,
    Open,
}

struct Session {
    book: Book,
    path: PathBuf,
    key: FileKey,
    accounts: Vec<db::Account>,
    kasas: Vec<db::Kasa>,
    parties: Vec<db::Party>,
    kontos: Vec<db::Konto>,
    balances: Vec<db::KontoBalance>,
    entries: Vec<db::Entry>,
    selected_kasa: Option<i64>,
    draft: Draft,
    kasa_draft: Option<KasaDraft>,
    status: String,
    error: String,
}

struct Draft {
    editing_id: Option<i64>,
    direction: Direction,
    date: String,
    amount: String,
    party_id: Option<i64>,
    new_party: String,
    konto_id: Option<i64>,
    konto_query: String,
    new_konto_code: String,
    new_konto_name: String,
    note: String,
    confirm_delete: bool,
    error: String,
}

impl Draft {
    fn fresh() -> Self {
        Self {
            editing_id: None,
            direction: Direction::Out,
            date: today(),
            amount: String::new(),
            party_id: None,
            new_party: String::new(),
            konto_id: None,
            konto_query: String::new(),
            new_konto_code: String::new(),
            new_konto_name: String::new(),
            note: String::new(),
            confirm_delete: false,
            error: String::new(),
        }
    }
}

struct KasaDraft {
    name: String,
    account_id: Option<i64>,
    account_name: String,
    account_number: String,
    account_bank: String,
    error: String,
}

impl eframe::App for BlagajnaApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        PAGE.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let next = match &mut self.screen {
            Screen::Start(state) => start_ui(ui, state),
            Screen::Open(session) => book_ui(ui, session),
        };
        if let Some(screen) = next {
            self.screen = screen;
        }
    }
}

fn start_ui(ui: &mut egui::Ui, state: &mut StartState) -> Option<Screen> {
    let mut opened = None;
    egui::CentralPanel::default().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(48.0);
            ui.label(egui::RichText::new("Благајна").size(22.0).strong().color(NAVY));
            ui.label(
                egui::RichText::new("Нова датотека, заштитена со лозинка.").color(MUTED),
            );
            ui.add_space(16.0);
        });
        ui.allocate_ui_with_layout(
            egui::vec2(420.0, 280.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_min_width(420.0);
                match state.mode {
                    StartMode::Choose => {
                        if primary_button(ui, "Нова датотека").clicked()
                            && let Some(path) = pick_save()
                        {
                            state.path = Some(ensure_db(path));
                            state.mode = StartMode::Create;
                            state.error.clear();
                        }
                        if quiet_button(ui, "Отвори датотека").clicked()
                            && let Some(path) = pick_open()
                        {
                            state.path = Some(path);
                            state.mode = StartMode::Open;
                            state.error.clear();
                        }
                    }
                    StartMode::Create | StartMode::Open => {
                        let creating = matches!(state.mode, StartMode::Create);
                        if let Some(path) = &state.path {
                            ui.label(egui::RichText::new(path.display().to_string()).color(MUTED));
                        }
                        ui.label("Лозинка");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.password)
                                .password(true)
                                .desired_width(280.0),
                        );
                        if creating {
                            ui.label("Потврди ја лозинката");
                            ui.add(
                                egui::TextEdit::singleline(&mut state.confirm)
                                    .password(true)
                                    .desired_width(280.0),
                            );
                        }
                        ui.label(egui::RichText::new("Отворањето трае момент.").color(MUTED));
                        let label = if creating { "Креирај" } else { "Отвори" };
                        if primary_button(ui, label).clicked() {
                            opened = unlock(state);
                        }
                        if quiet_button(ui, "Назад").clicked() {
                            *state = StartState::default();
                        }
                    }
                }
                if !state.error.is_empty() {
                    ui.colored_label(ui.visuals().error_fg_color, &state.error);
                }
            },
        );
    });
    opened
}

fn unlock(state: &mut StartState) -> Option<Screen> {
    let Some(path) = state.path.clone() else {
        state.error = "Одбери датотека.".into();
        return None;
    };
    if state.password.is_empty() {
        state.error = "Внеси лозинка.".into();
        return None;
    }
    let opened = if matches!(state.mode, StartMode::Create) {
        if state.password != state.confirm {
            state.error = "Лозинките не се исти.".into();
            return None;
        }
        crypto::create_book(&path, &state.password)
    } else {
        crypto::open_book(&path, &state.password)
    };
    state.password.clear();
    state.confirm.clear();
    match opened {
        Ok((book, key)) => match Session::new(book, path, key) {
            Ok(session) => Some(Screen::Open(session)),
            Err(error) => {
                state.error = error;
                None
            }
        },
        Err(error) => {
            state.error = error;
            None
        }
    }
}

fn book_ui(ui: &mut egui::Ui, session: &mut Session) -> Option<Screen> {
    let mut lock = false;
    egui::Panel::top("bar")
        .frame(
            egui::Frame::new()
                .fill(NAVY)
                .inner_margin(egui::Margin::symmetric(12, 10)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Благајна").strong().color(egui::Color32::WHITE));
                ui.label(
                    egui::RichText::new(session.path.display().to_string())
                        .color(egui::Color32::from_rgb(210, 224, 240)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, "Заклучи").clicked() {
                        lock = true;
                    }
                    if !session.error.is_empty() {
                        ui.label(
                            egui::RichText::new(&session.error)
                                .color(egui::Color32::from_rgb(255, 196, 196)),
                        );
                    } else if !session.status.is_empty() {
                        ui.label(egui::RichText::new(&session.status).color(GOLD));
                    }
                });
            });
        });
    egui::Panel::top("gold")
        .exact_size(3.0)
        .frame(egui::Frame::NONE.fill(GOLD))
        .show(ui, |_| {});

    egui::Panel::left("kasas")
        .exact_size(280.0)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(CARD)
                .stroke(egui::Stroke::new(1.0, LINE))
                .inner_margin(12)
                .outer_margin(8),
        )
        .show(ui, |ui| kasa_panel(ui, session));

    egui::CentralPanel::default().show(ui, |ui| entry_panel(ui, session));

    if session.kasa_draft.is_some() {
        kasa_window(ui.ctx(), session);
    }

    if lock {
        Some(Screen::Start(StartState::default()))
    } else {
        None
    }
}

fn kasa_row(ui: &mut egui::Ui, name: &str, detail: &str, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 46.0), egui::Sense::click());
    let fill = if selected {
        TINT
    } else if response.hovered() {
        egui::Color32::from_rgb(246, 249, 253)
    } else {
        CARD
    };
    ui.painter().rect_filled(rect, 6.0, fill);
    if selected {
        let bar = egui::Rect::from_min_size(rect.left_top(), egui::vec2(4.0, rect.height()));
        ui.painter().rect_filled(bar, 0.0, GOLD);
    }
    ui.painter().text(
        rect.left_top() + egui::vec2(12.0, 6.0),
        egui::Align2::LEFT_TOP,
        name,
        egui::FontId::new(15.0, egui::FontFamily::Proportional),
        NAVY,
    );
    ui.painter().text(
        rect.left_top() + egui::vec2(12.0, 26.0),
        egui::Align2::LEFT_TOP,
        detail,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        MUTED,
    );
    response
}

fn kasa_panel(ui: &mut egui::Ui, session: &mut Session) {
    ui.label(egui::RichText::new("Каси").size(22.0).strong().color(NAVY));
    if primary_button(ui, "Нова каса").clicked() {
        session.kasa_draft = Some(KasaDraft {
            name: String::new(),
            account_id: session.accounts.first().map(|account| account.id),
            account_name: String::new(),
            account_number: String::new(),
            account_bank: String::new(),
            error: String::new(),
        });
    }
    ui.separator();
    let mut select = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for kasa in &session.kasas {
            let selected = session.selected_kasa == Some(kasa.id);
            let detail = format!(
                "{} · {} ден.",
                if kasa.account_number.is_empty() {
                    kasa.account_name.as_str()
                } else {
                    kasa.account_number.as_str()
                },
                format_den(kasa.balance)
            );
            if kasa_row(ui, &kasa.name, &detail, selected).clicked() {
                select = Some(kasa.id);
            }
            ui.add_space(4.0);
        }
    });
    if let Some(id) = select {
        session.select_kasa(id);
    }
    ui.separator();
    if let Some(kasa) = session
        .kasas
        .iter()
        .find(|kasa| Some(kasa.id) == session.selected_kasa)
    {
        ui.label(
            egui::RichText::new(format!("Салдо: {} ден.", format_den(kasa.balance)))
                .strong()
                .color(NAVY),
        );
        for balance in &session.balances {
            ui.label(
                egui::RichText::new(format!(
                    "{} {} · {}",
                    balance.code,
                    balance.name,
                    format_den(balance.balance)
                ))
                .size(12.0)
                .color(MUTED),
            );
        }
    }
}

fn kasa_window(ctx: &egui::Context, session: &mut Session) {
    let mut open = true;
    let mut saved = None;
    egui::Window::new("Нова каса")
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            let accounts: Vec<(i64, String)> = session
                .accounts
                .iter()
                .map(|account| {
                    let label = if account.bank.is_empty() {
                        format!("{} {}", account.number, account.name)
                    } else {
                        format!("{} {} · {}", account.number, account.name, account.bank)
                    };
                    (account.id, label)
                })
                .collect();
            let Some(draft) = session.kasa_draft.as_mut() else {
                return;
            };
            ui.label("Име на каса");
            ui.text_edit_singleline(&mut draft.name);
            ui.label("Постоечка сметка");
            let selected = accounts
                .iter()
                .find(|account| Some(account.0) == draft.account_id)
                .map(|account| account.1.clone())
                .unwrap_or_else(|| "—".into());
            egui::ComboBox::from_id_salt("account")
                .selected_text(selected)
                .width(260.0)
                .show_ui(ui, |ui| {
                    for (id, label) in &accounts {
                        ui.selectable_value(&mut draft.account_id, Some(*id), label);
                    }
                });
            ui.separator();
            ui.label("Или нова сметка");
            ui.label("Име");
            ui.text_edit_singleline(&mut draft.account_name);
            ui.label("Број");
            ui.text_edit_singleline(&mut draft.account_number);
            ui.label("Банка");
            ui.text_edit_singleline(&mut draft.account_bank);
            if !draft.error.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, &draft.error);
            }
            if primary_button(ui, "Сними").clicked() {
                saved = Some(());
            }
        });
    if !open {
        session.kasa_draft = None;
        return;
    }
    if saved.is_some() {
        session.save_kasa();
    }
}

fn entry_panel(ui: &mut egui::Ui, session: &mut Session) {
    let Some(kasa_id) = session.selected_kasa else {
        ui.label("Додај каса за да внесуваш движења.");
        return;
    };
    ui.horizontal(|ui| {
        ui.radio_value(&mut session.draft.direction, Direction::In, Direction::In.label());
        ui.radio_value(&mut session.draft.direction, Direction::Out, Direction::Out.label());
        if let Some(number) = shown_number(session, kasa_id) {
            ui.label(egui::RichText::new(number).strong().color(BLUE));
        }
        if session.draft.editing_id.is_some() {
            ui.strong("Измена");
        }
    });
    egui::Grid::new("form")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label("Датум");
            ui.add(
                egui::TextEdit::singleline(&mut session.draft.date)
                    .desired_width(120.0)
                    .hint_text("гггг-мм-дд"),
            );
            ui.end_row();
            ui.label("Износ");
            ui.add(
                egui::TextEdit::singleline(&mut session.draft.amount)
                    .desired_width(120.0)
                    .hint_text("денари"),
            );
            ui.end_row();
            ui.label("Лице");
            party_combo(ui, session);
            ui.end_row();
            ui.label("Ново лице");
            ui.text_edit_singleline(&mut session.draft.new_party);
            ui.end_row();
            ui.label("Конто");
            konto_combo(ui, session);
            ui.end_row();
            ui.label("Ново конто");
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut session.draft.new_konto_code)
                        .desired_width(90.0)
                        .hint_text("шифра"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut session.draft.new_konto_name)
                        .desired_width(220.0)
                        .hint_text("име"),
                );
            });
            ui.end_row();
            ui.label("Забелешка");
            ui.add(
                egui::TextEdit::singleline(&mut session.draft.note).desired_width(320.0),
            );
            ui.end_row();
        });
    ui.horizontal(|ui| {
        let label = if session.draft.editing_id.is_some() {
            "Зачувај"
        } else {
            "Внеси"
        };
        if primary_button(ui, label).clicked() {
            session.save_entry(kasa_id);
        }
        if session.draft.editing_id.is_some() && quiet_button(ui, "Нов запис").clicked() {
            let date = session.draft.date.clone();
            session.draft = Draft::fresh();
            session.draft.date = date;
        }
        if session.draft.editing_id.is_some() {
            let delete_label = if session.draft.confirm_delete {
                "Потврди бришење"
            } else {
                "Избриши"
            };
            if quiet_button(ui, delete_label).clicked() {
                if session.draft.confirm_delete {
                    session.delete_selected();
                } else {
                    session.draft.confirm_delete = true;
                }
            }
        }
    });
    if !session.draft.error.is_empty() {
        ui.colored_label(ui.visuals().error_fg_color, &session.draft.error);
    }
    ui.separator();
    journal(ui, session);
}

fn party_combo(ui: &mut egui::Ui, session: &mut Session) {
    let parties: Vec<(i64, String)> = session
        .parties
        .iter()
        .map(|party| (party.id, party.name.clone()))
        .collect();
    let selected = parties
        .iter()
        .find(|party| Some(party.0) == session.draft.party_id)
        .map(|party| party.1.clone())
        .unwrap_or_else(|| "—".into());
    egui::ComboBox::from_id_salt("party")
        .selected_text(selected)
        .width(260.0)
        .show_ui(ui, |ui| {
            for (id, name) in &parties {
                ui.selectable_value(&mut session.draft.party_id, Some(*id), name);
            }
        });
}

fn konto_combo(ui: &mut egui::Ui, session: &mut Session) {
    let selected = session
        .kontos
        .iter()
        .find(|konto| Some(konto.id) == session.draft.konto_id)
        .map(|konto| format!("{} {}", konto.code, konto.name));
    let button_text = selected
        .as_deref()
        .map(short_text)
        .unwrap_or_else(|| "Одбери конто".to_string());
    let response = ui.add(
        egui::Button::new(
            egui::RichText::new(button_text).color(if selected.is_some() { TEXT } else { MUTED }),
        )
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0, LINE))
        .corner_radius(6.0)
        .min_size(egui::vec2(420.0, 28.0)),
    );
    let popup_id = egui::Popup::default_response_id(&response);
    let just_opened = response.clicked();
    let mut query = std::mem::take(&mut session.draft.konto_query);
    let mut picked = None;
    egui::Popup::from_toggle_button_response(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .width(520.0)
        .show(|ui| {
            ui.set_min_width(500.0);
            let state_id = ui.scope_id().with("konto_nav");
            let mut nav = if just_opened {
                KontoNav::default()
            } else {
                ui.data(|data| data.get_temp(state_id).unwrap_or_default())
            };
            let mut down = 0usize;
            let mut up = 0usize;
            let mut accept = false;
            if !just_opened {
                ui.input_mut(|input| {
                    down = input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown);
                    up = input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp);
                    accept = input.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                    if nav.from_keys {
                        accept = accept || input.consume_key(egui::Modifiers::NONE, egui::Key::Space);
                    }
                });
            }
            let edit = ui.add(
                egui::TextEdit::singleline(&mut query)
                    .hint_text("шифра или назив")
                    .desired_width(ui.available_width()),
            );
            if just_opened {
                edit.request_focus();
            }
            let needle = query.trim().to_lowercase();
            if nav.needle != needle {
                nav.highlight = 0;
                nav.needle = needle.clone();
                nav.from_keys = false;
            }
            let matched: Vec<(i64, String)> = if needle.is_empty() {
                Vec::new()
            } else {
                session
                    .kontos
                    .iter()
                    .filter(|konto| konto_matches(&konto.code, &konto.name, &needle))
                    .map(|konto| (konto.id, format!("{} {}", konto.code, konto.name)))
                    .collect()
            };
            let shown = matched.len().min(80);
            if shown == 0 {
                nav.highlight = 0;
            } else if nav.highlight >= shown {
                nav.highlight = shown - 1;
            }
            if shown > 0 {
                nav.highlight = (nav.highlight + down).min(shown - 1);
                nav.highlight = nav.highlight.saturating_sub(up);
                if down > 0 || up > 0 {
                    nav.from_keys = true;
                }
                if accept {
                    picked = Some(matched[nav.highlight].0);
                }
            }
            let keyboard_moved = down > 0 || up > 0;
            let pointer_moved = ui.input(|input| input.pointer.delta().length_sq() > 0.0);
            if needle.is_empty() {
                ui.label(
                    egui::RichText::new("Пиши шифра (400, 420, 700…) или назив.")
                        .small()
                        .color(MUTED),
                );
            } else if matched.is_empty() {
                ui.label("Нема такво конто.");
            } else {
                egui::ScrollArea::vertical()
                    .max_height(280.0)
                    .show(ui, |ui| {
                        for (index, (id, label)) in matched.iter().take(shown).enumerate() {
                            let row = ui.selectable_label(index == nav.highlight, label);
                            if pointer_moved && row.hovered() {
                                nav.highlight = index;
                            }
                            if row.clicked() {
                                picked = Some(*id);
                            }
                            if keyboard_moved && index == nav.highlight {
                                row.scroll_to_me(Some(egui::Align::Center));
                            }
                        }
                    });
                if matched.len() > shown {
                    ui.label(
                        egui::RichText::new(format!(
                            "Уште {} — стесни го пребарувањето.",
                            matched.len() - shown
                        ))
                        .small()
                        .color(MUTED),
                    );
                }
            }
            ui.data_mut(|data| data.insert_temp(state_id, nav));
        });
    if picked.is_some() {
        query.clear();
        egui::Popup::close_id(ui.ctx(), popup_id);
    }
    session.draft.konto_query = query;
    if let Some(id) = picked {
        session.draft.konto_id = Some(id);
    }
}

#[derive(Clone, Default)]
struct KontoNav {
    highlight: usize,
    needle: String,
    from_keys: bool,
}

fn konto_matches(code: &str, name: &str, needle: &str) -> bool {
    code.to_lowercase().contains(needle) || name.to_lowercase().contains(needle)
}

fn short_text(text: &str) -> String {
    let mut chars = text.chars();
    let short: String = chars.by_ref().take(72).collect();
    if chars.next().is_some() {
        format!("{short}…")
    } else {
        short
    }
}

fn shown_number(session: &Session, kasa_id: i64) -> Option<String> {
    if let Some(id) = session.draft.editing_id {
        return session
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| format_number(entry.direction, entry.number));
    }
    session
        .book
        .next_number(kasa_id, session.draft.direction, &session.draft.date)
        .ok()
        .map(|number| format_number(session.draft.direction, number))
}

fn journal(ui: &mut egui::Ui, session: &mut Session) {
    let mut pick = None;
    egui::ScrollArea::both().stick_to_bottom(true).show(ui, |ui| {
        egui::Grid::new("journal")
            .num_columns(8)
            .striped(true)
            .spacing([12.0, 4.0])
            .show(ui, |ui| {
                for title in ["Датум", "Број", "Насока", "Лице", "Конто", "Износ", "Салдо", "Забелешка"]
                {
                    ui.label(egui::RichText::new(title).strong().color(NAVY));
                }
                ui.end_row();
                let mut running = 0i64;
                for entry in &session.entries {
                    let signed = if entry.direction == Direction::In {
                        entry.amount
                    } else {
                        -entry.amount
                    };
                    running += signed;
                    let selected = session.draft.editing_id == Some(entry.id);
                    if ui
                        .selectable_label(selected, &entry.date)
                        .clicked()
                    {
                        pick = Some(entry.id);
                    }
                    ui.label(
                        egui::RichText::new(format_number(entry.direction, entry.number))
                            .strong()
                            .color(BLUE),
                    );
                    ui.label(entry.direction.label());
                    ui.label(&entry.party_name);
                    ui.label(format!("{} {}", entry.konto_code, entry.konto_name));
                    ui.label(format_den(signed));
                    ui.label(format_den(running));
                    ui.label(&entry.note);
                    ui.end_row();
                }
            });
    });
    if let Some(id) = pick {
        session.load_entry(id);
    }
}

impl Session {
    fn new(book: Book, path: PathBuf, key: FileKey) -> Result<Self, String> {
        let mut session = Self {
            book,
            path,
            key,
            accounts: Vec::new(),
            kasas: Vec::new(),
            parties: Vec::new(),
            kontos: Vec::new(),
            balances: Vec::new(),
            entries: Vec::new(),
            selected_kasa: None,
            draft: Draft::fresh(),
            kasa_draft: None,
            status: String::new(),
            error: String::new(),
        };
        session.reload()?;
        session.persist();
        Ok(session)
    }

    fn reload(&mut self) -> Result<(), String> {
        self.accounts = self.book.accounts()?;
        self.kasas = self.book.kasas()?;
        self.parties = self.book.parties()?;
        self.kontos = self.book.kontos()?;
        if self
            .selected_kasa
            .is_some_and(|id| !self.kasas.iter().any(|kasa| kasa.id == id))
        {
            self.selected_kasa = None;
        }
        if self.selected_kasa.is_none() {
            self.selected_kasa = self.kasas.first().map(|kasa| kasa.id);
        }
        self.reload_entries()
    }

    fn reload_entries(&mut self) -> Result<(), String> {
        if let Some(id) = self.selected_kasa {
            self.entries = self.book.entries(id)?;
            self.balances = self.book.konto_balances(id)?;
        } else {
            self.entries.clear();
            self.balances.clear();
        }
        Ok(())
    }

    fn select_kasa(&mut self, id: i64) {
        self.selected_kasa = Some(id);
        self.draft = Draft::fresh();
        if let Err(error) = self.reload_entries() {
            self.error = error;
        }
    }

    fn persist(&mut self) {
        match crypto::save_book(&self.path, &self.key, &mut self.book) {
            Ok(()) => {
                self.status = "Зачувано".into();
                self.error.clear();
            }
            Err(error) => self.error = error,
        }
    }

    fn save_kasa(&mut self) {
        let Some(draft) = session_kasa_draft(self) else {
            return;
        };
        let name = draft.name.trim().to_string();
        if name.is_empty() {
            if let Some(draft) = self.kasa_draft.as_mut() {
                draft.error = "Внеси име на каса.".into();
            }
            return;
        }
        let account_id = if !draft.account_number.trim().is_empty() {
            let number = draft.account_number.trim().to_string();
            let account_name = {
                let trimmed = draft.account_name.trim();
                if trimmed.is_empty() {
                    number.clone()
                } else {
                    trimmed.to_string()
                }
            };
            let bank = draft.account_bank.trim().to_string();
            match self.book.insert_account(&account_name, &number, &bank) {
                Ok(id) => id,
                Err(error) => {
                    if let Some(draft) = self.kasa_draft.as_mut() {
                        draft.error = error;
                    }
                    return;
                }
            }
        } else if let Some(id) = draft.account_id {
            id
        } else {
            if let Some(draft) = self.kasa_draft.as_mut() {
                draft.error = "Одбери или внеси сметка.".into();
            }
            return;
        };
        if let Err(error) = self.book.insert_kasa(&name, account_id) {
            if let Some(draft) = self.kasa_draft.as_mut() {
                draft.error = error;
            }
            return;
        }
        self.kasa_draft = None;
        self.selected_kasa = None;
        if let Err(error) = self.reload() {
            self.error = error;
            return;
        }
        self.persist();
    }

    fn save_entry(&mut self, kasa_id: i64) {
        self.draft.error.clear();
        self.draft.confirm_delete = false;
        let date = self.draft.date.trim().to_string();
        if NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_err() {
            self.draft.error = "Датумот е во облик гггг-мм-дд.".into();
            return;
        }
        let amount_text = self.draft.amount.replace(' ', "");
        let Ok(amount) = amount_text.parse::<i64>() else {
            self.draft.error = "Износот е цел број денари.".into();
            return;
        };
        if amount <= 0 {
            self.draft.error = "Износот мора да е поголем од нула.".into();
            return;
        }
        let party_id = if !self.draft.new_party.trim().is_empty() {
            let name = self.draft.new_party.trim().to_string();
            match self.book.party_id_by_name(&name) {
                Ok(Some(id)) => id,
                Ok(None) => match self.book.insert_party(&name) {
                    Ok(id) => id,
                    Err(error) => {
                        self.draft.error = error;
                        return;
                    }
                },
                Err(error) => {
                    self.draft.error = error;
                    return;
                }
            }
        } else if let Some(id) = self.draft.party_id {
            id
        } else {
            self.draft.error = "Одбери или внеси лице.".into();
            return;
        };
        let konto_id = if !self.draft.new_konto_code.trim().is_empty() {
            let code = self.draft.new_konto_code.trim().to_string();
            let name = {
                let trimmed = self.draft.new_konto_name.trim();
                if trimmed.is_empty() {
                    code.clone()
                } else {
                    trimmed.to_string()
                }
            };
            match self.book.konto_id_by_code(&code) {
                Ok(Some(id)) => id,
                Ok(None) => match self.book.insert_konto(&code, &name) {
                    Ok(id) => id,
                    Err(error) => {
                        self.draft.error = error;
                        return;
                    }
                },
                Err(error) => {
                    self.draft.error = error;
                    return;
                }
            }
        } else if let Some(id) = self.draft.konto_id {
            id
        } else {
            self.draft.error = "Одбери или внеси конто.".into();
            return;
        };
        let new = NewEntry {
            kasa_id,
            direction: self.draft.direction,
            date,
            party_id,
            konto_id,
            amount,
            note: self.draft.note.trim().to_string(),
        };
        let saved_number = if let Some(id) = self.draft.editing_id {
            let number = self
                .entries
                .iter()
                .find(|entry| entry.id == id)
                .map(|entry| entry.number)
                .unwrap_or(0);
            if let Err(error) = self.book.update_entry(id, &new) {
                self.draft.error = error;
                return;
            }
            number
        } else {
            match self.book.insert_entry(&new) {
                Ok(number) => number,
                Err(error) => {
                    self.draft.error = error;
                    return;
                }
            }
        };
        let direction = self.draft.direction;
        let saved = format_number(direction, saved_number);
        self.draft = Draft::fresh();
        self.draft.direction = direction;
        if let Err(error) = self.reload() {
            self.error = error;
            return;
        }
        self.persist();
        if self.error.is_empty() {
            self.status = format!("Зачувано {saved}");
        }
    }

    fn load_entry(&mut self, id: i64) {
        let Some(entry) = self.entries.iter().find(|entry| entry.id == id) else {
            return;
        };
        let editing_id = entry.id;
        let direction = entry.direction;
        let date = entry.date.clone();
        let amount = entry.amount.to_string();
        let party_id = entry.party_id;
        let konto_id = entry.konto_id;
        let note = entry.note.clone();
        self.draft = Draft {
            editing_id: Some(editing_id),
            direction,
            date,
            amount,
            party_id: Some(party_id),
            new_party: String::new(),
            konto_id: Some(konto_id),
            konto_query: String::new(),
            new_konto_code: String::new(),
            new_konto_name: String::new(),
            note,
            confirm_delete: false,
            error: String::new(),
        };
    }

    fn delete_selected(&mut self) {
        let Some(id) = self.draft.editing_id else {
            return;
        };
        if let Err(error) = self.book.delete_entry(id) {
            self.draft.error = error;
            return;
        }
        self.draft = Draft::fresh();
        if let Err(error) = self.reload() {
            self.error = error;
            return;
        }
        self.persist();
    }
}

fn session_kasa_draft(session: &Session) -> Option<KasaDraft> {
    session.kasa_draft.as_ref().map(|draft| KasaDraft {
        name: draft.name.clone(),
        account_id: draft.account_id,
        account_name: draft.account_name.clone(),
        account_number: draft.account_number.clone(),
        account_bank: draft.account_bank.clone(),
        error: draft.error.clone(),
    })
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn pick_save() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Благајна", &["db"])
        .set_file_name("blagajna.db")
        .save_file()
}

fn pick_open() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Благајна", &["db"])
        .pick_file()
}

fn ensure_db(path: PathBuf) -> PathBuf {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("db") => path,
        _ => {
            let mut text = path.into_os_string();
            text.push(".db");
            PathBuf::from(text)
        }
    }
}
