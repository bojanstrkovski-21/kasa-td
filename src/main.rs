mod crypto;
mod db;

use std::path::PathBuf;

use chrono::NaiveDate;

use crate::crypto::FileKey;
use crate::db::{Book, Direction, NewEntry, format_den, format_number};

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([860.0, 520.0])
            .with_title("Благајна"),
        ..Default::default()
    };
    eframe::run_native(
        "Благајна",
        native_options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(BlagajnaApp::default()))
        }),
    )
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
            ui.heading("Благајна");
            ui.label("Нова датотека, заштитена со лозинка.");
            ui.add_space(16.0);
        });
        ui.allocate_ui_with_layout(
            egui::vec2(420.0, 280.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_min_width(420.0);
                match state.mode {
                    StartMode::Choose => {
                        if ui.button("Нова датотека").clicked()
                            && let Some(path) = pick_save()
                        {
                            state.path = Some(ensure_db(path));
                            state.mode = StartMode::Create;
                            state.error.clear();
                        }
                        if ui.button("Отвори датотека").clicked()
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
                            ui.label(path.display().to_string());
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
                        ui.label("Отворањето трае момент.");
                        let label = if creating { "Креирај" } else { "Отвори" };
                        if ui.button(label).clicked() {
                            opened = unlock(state);
                        }
                        if ui.button("Назад").clicked() {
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
    egui::Panel::top("bar").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.strong(session.path.display().to_string());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Заклучи").clicked() {
                    lock = true;
                }
                if !session.error.is_empty() {
                    ui.colored_label(ui.visuals().error_fg_color, &session.error);
                } else if !session.status.is_empty() {
                    ui.weak(&session.status);
                }
            });
        });
    });

    egui::Panel::left("kasas")
        .exact_size(280.0)
        .resizable(false)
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

fn kasa_panel(ui: &mut egui::Ui, session: &mut Session) {
    ui.heading("Каси");
    if ui.button("Нова каса").clicked() {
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
            let response = ui.selectable_label(selected, &kasa.name);
            if response.clicked() {
                select = Some(kasa.id);
            }
            ui.weak(format!(
                "{} · {} ден.",
                if kasa.account_number.is_empty() {
                    kasa.account_name.as_str()
                } else {
                    kasa.account_number.as_str()
                },
                format_den(kasa.balance)
            ));
            ui.add_space(6.0);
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
        ui.label(format!("Салдо: {} ден.", format_den(kasa.balance)));
        for balance in &session.balances {
            ui.small(format!(
                "{} {} · {}",
                balance.code,
                balance.name,
                format_den(balance.balance)
            ));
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
            if ui.button("Сними").clicked() {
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
        ui.radio_value(&mut session.draft.direction, Direction::In, "Влез");
        ui.radio_value(&mut session.draft.direction, Direction::Out, "Излез");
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
        if ui.button(label).clicked() {
            session.save_entry(kasa_id);
        }
        if session.draft.editing_id.is_some() && ui.button("Нов запис").clicked() {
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
            if ui.button(delete_label).clicked() {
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
    let kontos: Vec<(i64, String)> = session
        .kontos
        .iter()
        .map(|konto| (konto.id, format!("{} {}", konto.code, konto.name)))
        .collect();
    let selected = kontos
        .iter()
        .find(|konto| Some(konto.0) == session.draft.konto_id)
        .map(|konto| konto.1.clone())
        .unwrap_or_else(|| "—".into());
    egui::ComboBox::from_id_salt("konto")
        .selected_text(selected)
        .width(320.0)
        .show_ui(ui, |ui| {
            for (id, label) in &kontos {
                ui.selectable_value(&mut session.draft.konto_id, Some(*id), label);
            }
        });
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
                    ui.strong(title);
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
                    ui.label(format_number(entry.direction, entry.number));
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
        let result = if let Some(id) = self.draft.editing_id {
            self.book.update_entry(id, &new)
        } else {
            self.book.insert_entry(&new).map(|_| ())
        };
        if let Err(error) = result {
            self.draft.error = error;
            return;
        }
        let direction = self.draft.direction;
        self.draft = Draft::fresh();
        self.draft.direction = direction;
        if let Err(error) = self.reload() {
            self.error = error;
            return;
        }
        self.persist();
    }

    fn load_entry(&mut self, id: i64) {
        let Some(entry) = self.entries.iter().find(|entry| entry.id == id) else {
            return;
        };
        self.draft = Draft {
            editing_id: Some(entry.id),
            direction: entry.direction,
            date: entry.date.clone(),
            amount: entry.amount.to_string(),
            party_id: Some(entry.party_id),
            new_party: String::new(),
            konto_id: Some(entry.konto_id),
            new_konto_code: String::new(),
            new_konto_name: String::new(),
            note: entry.note.clone(),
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
