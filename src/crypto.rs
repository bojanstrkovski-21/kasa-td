use std::path::Path;

use aes_gcm::{
    Aes256Gcm, KeyInit,
    aead::{Aead, array::Array},
};
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::Zeroize;

use crate::db::Book;

const MAGIC: &[u8; 4] = b"BLG1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;

pub struct FileKey {
    pub salt: [u8; SALT_LEN],
    key: [u8; 32],
}

impl Drop for FileKey {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

impl FileKey {
    pub fn new(password: &str) -> Result<Self, String> {
        let mut salt = [0u8; SALT_LEN];
        getrandom::fill(&mut salt).map_err(|error| error.to_string())?;
        Self::derive(password, salt)
    }

    pub fn derive(password: &str, salt: [u8; SALT_LEN]) -> Result<Self, String> {
        let params = Params::new(19 * 1024, 2, 1, Some(32)).map_err(|error| error.to_string())?;
        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut key = [0u8; 32];
        argon
            .hash_password_into(password.as_bytes(), &salt, &mut key)
            .map_err(|error| error.to_string())?;
        Ok(Self { salt, key })
    }
}

pub fn create_book(path: &Path, password: &str) -> Result<(Book, FileKey), String> {
    let mut book = Book::empty()?;
    let key = FileKey::new(password)?;
    save_book(path, &key, &mut book)?;
    Ok((book, key))
}

pub fn open_book(path: &Path, password: &str) -> Result<(Book, FileKey), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    if bytes.len() < MAGIC.len() + SALT_LEN + NONCE_LEN + 16 || bytes.get(..4) != Some(MAGIC) {
        return Err("Ова не е датотека на благајна.".into());
    }
    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&bytes[4..4 + SALT_LEN]);
    let key = FileKey::derive(password, salt)?;
    let mut plain = decrypt(&bytes, &key)?;
    let book = Book::from_bytes(&plain)?;
    plain.zeroize();
    Ok((book, key))
}

pub fn save_book(path: &Path, key: &FileKey, book: &mut Book) -> Result<(), String> {
    let mut plain = book.to_bytes()?;
    let encrypted = encrypt(&plain, key)?;
    plain.zeroize();
    atomic_write(path, &encrypted)
}

fn encrypt(plain: &[u8], key: &FileKey) -> Result<Vec<u8>, String> {
    let mut nonce_bytes = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce_bytes).map_err(|error| error.to_string())?;
    let cipher = Aes256Gcm::new_from_slice(&key.key).map_err(|_| "Шифрирањето не успеа.".to_string())?;
    let nonce = Array::from(nonce_bytes);
    let ciphertext = cipher
        .encrypt(&nonce, plain)
        .map_err(|_| "Шифрирањето не успеа.".to_string())?;
    let mut out = Vec::with_capacity(4 + SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&key.salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

fn decrypt(bytes: &[u8], key: &FileKey) -> Result<Vec<u8>, String> {
    let nonce_at = 4 + SALT_LEN;
    let cipher_at = nonce_at + NONCE_LEN;
    let mut nonce_bytes = [0u8; NONCE_LEN];
    nonce_bytes.copy_from_slice(&bytes[nonce_at..cipher_at]);
    let cipher = Aes256Gcm::new_from_slice(&key.key).map_err(|_| {
        "Погрешна лозинка или оштетена датотека.".to_string()
    })?;
    let nonce = Array::from(nonce_bytes);
    cipher
        .decrypt(&nonce, &bytes[cipher_at..])
        .map_err(|_| "Погрешна лозинка или оштетена датотека.".to_string())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|error| error.to_string())?;
    if path.exists() {
        let bak = path.with_extension("bak");
        let _ = std::fs::remove_file(&bak);
        if let Err(error) = std::fs::rename(path, &bak) {
            let _ = std::fs::remove_file(&tmp);
            return Err(error.to_string());
        }
        if let Err(error) = std::fs::rename(&tmp, path) {
            let _ = std::fs::rename(&bak, path);
            return Err(error.to_string());
        }
        let _ = std::fs::remove_file(&bak);
    } else if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(error.to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrong_password_does_not_open() {
        let dir = std::env::temp_dir().join(format!(
            "blagajna-test-{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("book.db");
        let _ = std::fs::remove_file(&path);
        let (book, key) = create_book(&path, "точна лозинка").unwrap();
        drop(book);
        drop(key);
        let (mut book, key) = open_book(&path, "точна лозинка").unwrap();
        let account = book.insert_account("Сметка", "100", "Банка").unwrap();
        book.insert_kasa("Каса", account).unwrap();
        save_book(&path, &key, &mut book).unwrap();
        drop(book);
        drop(key);
        assert!(open_book(&path, "друга").is_err());
        let (book, key) = open_book(&path, "точна лозинка").unwrap();
        assert_eq!(book.kasas().unwrap().len(), 1);
        drop(key);
        let _ = std::fs::remove_file(&path);
    }
}
