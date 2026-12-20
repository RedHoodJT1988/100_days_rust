use aes::Aes256;
use cbc::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use cbc::{Decryptor, Encryptor};
use rand::{rngs::OsRng, RngCore};
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};

type Aes256CbcEncryptor = Encryptor<Aes256>;
type Aes256CbcDecryptor = Decryptor<Aes256>;

const KEY: &[u8; 32] = b"an_example_very_secure_key_32byt";
const IV_SIZE: usize = 16;
const DB_FILE: &str = "notes.db";

fn encrypt(plain_text: &str) -> String {
    let mut iv = [0u8; IV_SIZE];
    OsRng.fill_bytes(&mut iv);
    let cipher = Aes256CbcEncryptor::new(KEY.into(), (&iv).into());
    let ciphertext = cipher.encrypt_padded_vec_mut::<Pkcs7>(plain_text.as_bytes());
    let mut encrypted_data = iv.to_vec();
    encrypted_data.extend_from_slice(&ciphertext);
    hex::encode(encrypted_data)
}

fn decrypt(cipher_hex: &str) -> Result<String, String> {
    let bytes = hex::decode(cipher_hex)
        .map_err(|_| "Invalid hexadecimal data".to_string())?;
    if bytes.len() < IV_SIZE + 16 || (bytes.len() - IV_SIZE) % 16 != 0 {
        return Err("Invalid encrypted data length".to_string());
    }
    let (iv, ciphertext) = bytes.split_at(IV_SIZE);
    let cipher = Aes256CbcDecryptor::new_from_slices(KEY, iv)
        .map_err(|_| "Invalid encryption key or IV".to_string())?;
    let decrypted = cipher.decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
        .map_err(|_| "Decryption failed".to_string())?;
    String::from_utf8(decrypted).map_err(|_| "Invalid UTF-8 data".to_string())
}

fn write_note() {
    print!("\n📝 Enter your note: ");
    io::stdout().flush().unwrap();
    let mut note = String::new();
    if let Err(error) = io::stdin().read_line(&mut note) {
        println!("❌ Failed to read input: {}", error);
        return;
    }
    let note = note.trim();
    if note.is_empty() {
        println!("❌ Note cannot be empty.");
        return;
    }
    let encrypted = encrypt(note);
    let mut file = match OpenOptions::new().create(true).append(true).open(DB_FILE) {
        Ok(file) => file,
        Err(error) => {
            println!("❌ Cannot open file: {}", error);
            return;
        }
    };
    match writeln!(file, "{}", encrypted) {
        Ok(_) => println!("🔐 Note saved successfully."),
        Err(error) => println!("❌ Failed to save note: {}", error),
    }
}

fn read_notes() {
    println!("\n🔓 Decrypting all notes:\n");
    let file = match fs::File::open(DB_FILE) {
        Ok(file) => file,
        Err(error) => {
            println!("❌ Cannot open notes: {}", error);
            return;
        }
    };
    let reader = io::BufReader::new(file);
    for (i, line) in reader.lines().enumerate() {
        match line {
            Ok(encrypted) => match decrypt(&encrypted) {
                Ok(decrypted) => println!("{}. {}", i + 1, decrypted),
                Err(error) => println!("{}. ❌ Failed to decrypt note: {}", i + 1, error),
            },
            Err(error) => println!("❌ Failed to read note: {}", error),
        }
    }
}

fn main() {
    println!("================================");
    println!("   🔏 Encrypted Notes Manager");
    println!("================================");
    println!("1) Write a note");
    println!("2) Read all notes");
    print!("\nChoose an option: ");
    io::stdout().flush().unwrap();
    let mut choice = String::new();
    if let Err(error) = io::stdin().read_line(&mut choice) {
        println!("❌ Failed to read input: {}", error);
        return;
    }
    match choice.trim() {
        "1" => write_note(),
        "2" => read_notes(),
        _ => println!("❌ Invalid option"),
    }
}