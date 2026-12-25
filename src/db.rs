use rusqlite::{Connection, OptionalExtension, params};

const SCHEMA: &str = "
PRAGMA foreign_keys = ON;

CREATE TABLE meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE account (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    number TEXT NOT NULL,
    bank TEXT NOT NULL
);

CREATE TABLE kasa (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES account(id),
    name TEXT NOT NULL
);

CREATE TABLE party (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE konto (
    id INTEGER PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    class TEXT NOT NULL
);

CREATE TABLE entry (
    id INTEGER PRIMARY KEY,
    kasa_id INTEGER NOT NULL REFERENCES kasa(id),
    direction TEXT NOT NULL CHECK (direction IN ('in', 'out')),
    date TEXT NOT NULL,
    number INTEGER NOT NULL,
    party_id INTEGER NOT NULL REFERENCES party(id),
    konto_id INTEGER NOT NULL REFERENCES konto(id),
    amount INTEGER NOT NULL CHECK (amount > 0),
    note TEXT NOT NULL DEFAULT ''
);

CREATE UNIQUE INDEX entry_number
    ON entry (kasa_id, direction, substr(date, 1, 4), number);
CREATE INDEX entry_kasa_date ON entry (kasa_id, date);
";

const KONTA_SEED: &str = include_str!("../data/konta_seed.csv");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    In,
    Out,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::In => "in",
            Direction::Out => "out",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Direction::In => "каса-прими",
            Direction::Out => "каса-исплати",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Direction::In => "КП",
            Direction::Out => "КИ",
        }
    }

    fn parse(value: &str) -> Self {
        if value == "in" {
            Direction::In
        } else {
            Direction::Out
        }
    }
}

pub struct Account {
    pub id: i64,
    pub name: String,
    pub number: String,
    pub bank: String,
}

pub struct Kasa {
    pub id: i64,
    pub name: String,
    pub account_name: String,
    pub account_number: String,
    pub balance: i64,
}

pub struct Party {
    pub id: i64,
    pub name: String,
}

pub struct Konto {
    pub id: i64,
    pub code: String,
    pub name: String,
}

pub struct KontoBalance {
    pub code: String,
    pub name: String,
    pub balance: i64,
}

pub struct Entry {
    pub id: i64,
    pub direction: Direction,
    pub date: String,
    pub number: i64,
    pub amount: i64,
    pub note: String,
    pub party_id: i64,
    pub party_name: String,
    pub konto_id: i64,
    pub konto_code: String,
    pub konto_name: String,
}

pub struct NewEntry {
    pub kasa_id: i64,
    pub direction: Direction,
    pub date: String,
    pub party_id: i64,
    pub konto_id: i64,
    pub amount: i64,
    pub note: String,
}

pub struct Book {
    conn: Connection,
}

fn err(error: impl ToString) -> String {
    error.to_string()
}

fn official_kontos() -> Vec<(&'static str, &'static str, &'static str)> {
    KONTA_SEED
        .lines()
        .skip(1)
        .filter_map(|line| {
            if line.is_empty() {
                return None;
            }
            let mut parts = line.splitn(4, ';');
            let code = parts.next()?.trim();
            let _short = parts.next()?;
            let name = parts.next()?.trim();
            let class = parts.next()?.trim();
            if class != "4" && class != "7" {
                return None;
            }
            Some((code, name, class))
        })
        .collect()
}

fn official_konto(code: &str) -> Option<(&'static str, &'static str)> {
    official_kontos()
        .into_iter()
        .find(|(row, _, _)| *row == code)
        .map(|(_, name, class)| (name, class))
}

impl Book {
    pub fn empty() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(err)?;
        conn.execute_batch(SCHEMA).map_err(err)?;
        conn.execute(
            "INSERT INTO meta (key, value) VALUES ('schema', '2')",
            [],
        )
        .map_err(err)?;
        let book = Self { conn };
        book.ensure_official_kontos()?;
        Ok(book)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut conn = Connection::open_in_memory().map_err(err)?;
        conn.deserialize_read_exact(rusqlite::MAIN_DB, bytes, bytes.len(), false)
            .map_err(err)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(err)?;
        let version: String = conn
            .query_row(
                "SELECT value FROM meta WHERE key = 'schema'",
                [],
                |row| row.get(0),
            )
            .map_err(|_| "Датотеката не е благајна.".to_string())?;
        if version == "1" {
            conn.execute(
                "ALTER TABLE konto ADD COLUMN class TEXT NOT NULL DEFAULT ''",
                [],
            )
            .map_err(err)?;
        } else if version != "2" {
            return Err(format!("Неподдржана верзија на датотеката: {version}."));
        }
        let book = Self { conn };
        book.ensure_official_kontos()?;
        Ok(book)
    }

    pub fn to_bytes(&mut self) -> Result<Vec<u8>, String> {
        let data = self.conn.serialize(rusqlite::MAIN_DB).map_err(err)?;
        Ok(match data {
            rusqlite::serialize::Data::Owned(bytes) => bytes.to_vec(),
            rusqlite::serialize::Data::Shared(bytes) => bytes.to_vec(),
        })
    }

    pub fn accounts(&self) -> Result<Vec<Account>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, number, bank FROM account ORDER BY id")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Account {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    number: row.get(2)?,
                    bank: row.get(3)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn insert_account(&self, name: &str, number: &str, bank: &str) -> Result<i64, String> {
        self.conn
            .execute(
                "INSERT INTO account (name, number, bank) VALUES (?1, ?2, ?3)",
                params![name, number, bank],
            )
            .map_err(err)?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn kasas(&self) -> Result<Vec<Kasa>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT k.id, k.name, a.name, a.number,
                        COALESCE(SUM(CASE e.direction WHEN 'in' THEN e.amount ELSE -e.amount END), 0)
                 FROM kasa k
                 JOIN account a ON a.id = k.account_id
                 LEFT JOIN entry e ON e.kasa_id = k.id
                 GROUP BY k.id
                 ORDER BY k.id",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Kasa {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    account_name: row.get(2)?,
                    account_number: row.get(3)?,
                    balance: row.get(4)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn insert_kasa(&self, name: &str, account_id: i64) -> Result<i64, String> {
        self.conn
            .execute(
                "INSERT INTO kasa (name, account_id) VALUES (?1, ?2)",
                params![name, account_id],
            )
            .map_err(err)?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn parties(&self) -> Result<Vec<Party>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name FROM party ORDER BY name, id")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Party {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn party_id_by_name(&self, name: &str) -> Result<Option<i64>, String> {
        self.conn
            .query_row(
                "SELECT id FROM party WHERE name = ?1 ORDER BY id LIMIT 1",
                [name],
                |row| row.get(0),
            )
            .optional()
            .map_err(err)
    }

    pub fn insert_party(&self, name: &str) -> Result<i64, String> {
        self.conn
            .execute("INSERT INTO party (name) VALUES (?1)", [name])
            .map_err(err)?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn kontos(&self) -> Result<Vec<Konto>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, code, name FROM konto ORDER BY code")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Konto {
                    id: row.get(0)?,
                    code: row.get(1)?,
                    name: row.get(2)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn konto_id_by_code(&self, code: &str) -> Result<Option<i64>, String> {
        self.conn
            .query_row("SELECT id FROM konto WHERE code = ?1", [code], |row| {
                row.get(0)
            })
            .optional()
            .map_err(err)
    }

    pub fn insert_konto(&self, code: &str, name: &str) -> Result<i64, String> {
        let (name, class) = match official_konto(code) {
            Some((official, class)) => (official.to_string(), class.to_string()),
            None => {
                let class = if code.starts_with('4') {
                    "4"
                } else if code.starts_with('7') {
                    "7"
                } else {
                    ""
                };
                (name.to_string(), class.to_string())
            }
        };
        self.conn
            .execute(
                "INSERT INTO konto (code, name, class) VALUES (?1, ?2, ?3)",
                params![code, name, class],
            )
            .map_err(err)?;
        Ok(self.conn.last_insert_rowid())
    }

    fn ensure_official_kontos(&self) -> Result<(), String> {
        self.conn.execute_batch("BEGIN").map_err(err)?;
        for (code, name, class) in official_kontos() {
            let updated = self
                .conn
                .execute(
                    "UPDATE konto SET name = ?1, class = ?2 WHERE code = ?3",
                    params![name, class, code],
                )
                .map_err(err)?;
            if updated == 0 {
                self.conn
                    .execute(
                        "INSERT INTO konto (code, name, class) VALUES (?1, ?2, ?3)",
                        params![code, name, class],
                    )
                    .map_err(err)?;
            }
        }
        self.conn
            .execute("UPDATE meta SET value = '2' WHERE key = 'schema'", [])
            .map_err(err)?;
        self.conn.execute_batch("COMMIT").map_err(err)?;
        Ok(())
    }

    pub fn entries(&self, kasa_id: i64) -> Result<Vec<Entry>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT e.id, e.direction, e.date, e.number, e.amount, e.note,
                        e.party_id, p.name, e.konto_id, k.code, k.name
                 FROM entry e
                 JOIN party p ON p.id = e.party_id
                 JOIN konto k ON k.id = e.konto_id
                 WHERE e.kasa_id = ?1
                 ORDER BY e.date, e.number, e.id",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([kasa_id], |row| {
                let direction: String = row.get(1)?;
                Ok(Entry {
                    id: row.get(0)?,
                    direction: Direction::parse(&direction),
                    date: row.get(2)?,
                    number: row.get(3)?,
                    amount: row.get(4)?,
                    note: row.get(5)?,
                    party_id: row.get(6)?,
                    party_name: row.get(7)?,
                    konto_id: row.get(8)?,
                    konto_code: row.get(9)?,
                    konto_name: row.get(10)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn konto_balances(&self, kasa_id: i64) -> Result<Vec<KontoBalance>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT k.code, k.name,
                        SUM(CASE e.direction WHEN 'in' THEN e.amount ELSE -e.amount END)
                 FROM entry e
                 JOIN konto k ON k.id = e.konto_id
                 WHERE e.kasa_id = ?1
                 GROUP BY k.id
                 ORDER BY k.code",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([kasa_id], |row| {
                Ok(KontoBalance {
                    code: row.get(0)?,
                    name: row.get(1)?,
                    balance: row.get(2)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn next_number(&self, kasa_id: i64, direction: Direction, date: &str) -> Result<i64, String> {
        let year = date.get(..4).unwrap_or("");
        self.conn
            .query_row(
                "SELECT COALESCE(MAX(number), 0) + 1
                 FROM entry
                 WHERE kasa_id = ?1 AND direction = ?2 AND substr(date, 1, 4) = ?3",
                params![kasa_id, direction.as_str(), year],
                |row| row.get(0),
            )
            .map_err(err)
    }

    pub fn insert_entry(&self, new: &NewEntry) -> Result<i64, String> {
        let tx = self.conn.unchecked_transaction().map_err(err)?;
        let year = new.date.get(..4).unwrap_or("");
        let number: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(number), 0) + 1
                 FROM entry
                 WHERE kasa_id = ?1 AND direction = ?2 AND substr(date, 1, 4) = ?3",
                params![new.kasa_id, new.direction.as_str(), year],
                |row| row.get(0),
            )
            .map_err(err)?;
        tx.execute(
            "INSERT INTO entry
                (kasa_id, direction, date, number, party_id, konto_id, amount, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                new.kasa_id,
                new.direction.as_str(),
                new.date,
                number,
                new.party_id,
                new.konto_id,
                new.amount,
                new.note
            ],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(number)
    }

    pub fn update_entry(&self, id: i64, new: &NewEntry) -> Result<(), String> {
        let number: i64 = self
            .conn
            .query_row("SELECT number FROM entry WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .map_err(|_| "Записот не постои.".to_string())?;
        let year = new.date.get(..4).unwrap_or("");
        let clash: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM entry
                 WHERE kasa_id = ?1 AND direction = ?2 AND substr(date, 1, 4) = ?3
                   AND number = ?4 AND id <> ?5",
                params![new.kasa_id, new.direction.as_str(), year, number, id],
                |row| row.get(0),
            )
            .map_err(err)?;
        if clash > 0 {
            return Err("Тој број веќе постои за таа година и насока.".into());
        }
        self.conn
            .execute(
                "UPDATE entry
                 SET direction = ?1, date = ?2, party_id = ?3, konto_id = ?4,
                     amount = ?5, note = ?6
                 WHERE id = ?7",
                params![
                    new.direction.as_str(),
                    new.date,
                    new.party_id,
                    new.konto_id,
                    new.amount,
                    new.note,
                    id
                ],
            )
            .map_err(err)?;
        Ok(())
    }

    pub fn delete_entry(&self, id: i64) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM entry WHERE id = ?1", [id])
            .map_err(err)?;
        Ok(())
    }
}

pub fn format_den(amount: i64) -> String {
    let negative = amount < 0;
    let digits = amount.abs().to_string();
    let mut grouped = String::new();
    for (index, ch) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(ch);
    }
    let mut text: String = grouped.chars().rev().collect();
    if negative {
        text.insert(0, '-');
    }
    text
}

pub fn format_number(direction: Direction, number: i64) -> String {
    format!("{}-{:03}", direction.prefix(), number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_class(book: &Book, class: &str) -> i64 {
        book.conn
            .query_row(
                "SELECT COUNT(*) FROM konto WHERE class = ?1",
                [class],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn class_of(book: &Book, code: &str) -> String {
        book.conn
            .query_row("SELECT class FROM konto WHERE code = ?1", [code], |row| {
                row.get(0)
            })
            .unwrap()
    }

    fn first_id_in_class(book: &Book, class: &str) -> i64 {
        book.conn
            .query_row(
                "SELECT id FROM konto WHERE class = ?1 ORDER BY code LIMIT 1",
                [class],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn grows_after_reload_and_numbers_series() {
        let book = Book::empty().unwrap();
        let bytes = {
            let mut book = book;
            let snapshot = book.to_bytes().unwrap();
            snapshot
        };
        let book = Book::from_bytes(&bytes).unwrap();
        let account = book.insert_account("Трезор", "7030", "НБРСМ").unwrap();
        let kasa = book.insert_kasa("Главна", account).unwrap();
        let party = book.insert_party("НБРСМ").unwrap();
        let konto = book.kontos().unwrap()[0].id;
        for index in 0..40 {
            let id = book
                .insert_entry(&NewEntry {
                    kasa_id: kasa,
                    direction: if index % 2 == 0 {
                        Direction::In
                    } else {
                        Direction::Out
                    },
                    date: "2026-01-02".into(),
                    party_id: party,
                    konto_id: konto,
                    amount: 100,
                    note: String::new(),
                })
                .unwrap();
            assert!(id > 0);
        }
        let entries = book.entries(kasa).unwrap();
        assert_eq!(entries.len(), 40);
        assert_eq!(entries[0].number, 1);
        assert_eq!(entries[1].number, 1);
        assert_eq!(entries[2].number, 2);
        assert_eq!(format_number(Direction::In, 1), "КП-001");
        assert_eq!(format_number(Direction::Out, 2), "КИ-002");
        assert_eq!(book.next_number(kasa, Direction::In, "2026-01-02").unwrap(), 21);
        assert_eq!(book.next_number(kasa, Direction::Out, "2026-01-02").unwrap(), 21);
        assert_eq!(book.kasas().unwrap()[0].balance, 0);
    }

    #[test]
    fn ministry_kontos_use_the_full_official_name() {
        let book = Book::empty().unwrap();
        assert_eq!(count_class(&book, "4"), 393);
        assert_eq!(count_class(&book, "7"), 592);
        let travel = book
            .kontos()
            .unwrap()
            .into_iter()
            .find(|konto| konto.code == "420120")
            .unwrap();
        assert_eq!(travel.name, "Патување во земјата - патни расходи");
        book.conn
            .execute(
                "UPDATE konto SET name = 'скратено' WHERE code = '420120'",
                [],
            )
            .unwrap();
        let bytes = {
            let mut book = book;
            book.to_bytes().unwrap()
        };
        let book = Book::from_bytes(&bytes).unwrap();
        let travel = book
            .kontos()
            .unwrap()
            .into_iter()
            .find(|konto| konto.code == "420120")
            .unwrap();
        assert_eq!(travel.name, "Патување во земјата - патни расходи");
        assert_eq!(class_of(&book, "420120"), "4");
    }

    #[test]
    fn either_class_saves_on_either_direction() {
        let book = Book::empty().unwrap();
        let account = book.insert_account("Трезор", "1", "Банка").unwrap();
        let kasa = book.insert_kasa("Главна", account).unwrap();
        let party = book.insert_party("Лице").unwrap();
        let class4 = first_id_in_class(&book, "4");
        let class7 = first_id_in_class(&book, "7");
        for (direction, konto_id) in [
            (Direction::In, class4),
            (Direction::In, class7),
            (Direction::Out, class4),
            (Direction::Out, class7),
        ] {
            book.insert_entry(&NewEntry {
                kasa_id: kasa,
                direction,
                date: "2026-03-01".into(),
                party_id: party,
                konto_id,
                amount: 50,
                note: String::new(),
            })
            .unwrap();
        }
        let entries = book.entries(kasa).unwrap();
        assert_eq!(entries.len(), 4);
        assert!(entries.iter().any(|entry| {
            entry.direction == Direction::In && entry.konto_id == class4
        }));
        assert!(entries.iter().any(|entry| {
            entry.direction == Direction::In && entry.konto_id == class7
        }));
        assert!(entries.iter().any(|entry| {
            entry.direction == Direction::Out && entry.konto_id == class4
        }));
        assert!(entries.iter().any(|entry| {
            entry.direction == Direction::Out && entry.konto_id == class7
        }));
    }
}
