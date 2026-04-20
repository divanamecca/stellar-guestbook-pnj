#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data untuk pesan di guestbook [cite: 318-320]
#[contracttype]
#[derive(Clone, Debug)]
pub struct Message {
    pub id: u64,
    pub author: String, // Mengganti 'title' menjadi 'author' sesuai README [cite: 503]
    pub content: String,
}

// Storage key untuk data guestbook [cite: 377-378]
const GUESTBOOK_DATA: Symbol = symbol_short!("GUEST_D");

#[contract]
pub struct GuestbookContract;

#[contractimpl]
impl GuestbookContract {
    // Fungsi untuk mengambil semua pesan [cite: 344, 346, 510]
    pub fn get_messages(env: Env) -> Vec<Message> {
        env.storage()
            .instance()
            .get(&GUESTBOOK_DATA)
            .unwrap_or(Vec::new(&env)) // [cite: 380]
    }

    // Fungsi untuk menambahkan pesan baru [cite: 347, 349, 502]
    pub fn add_message(env: Env, author: String, content: String) -> String {
        let mut messages: Vec<Message> = env.storage()
            .instance()
            .get(&GUESTBOOK_DATA)
            .unwrap_or(Vec::new(&env));
        
        // Membuat objek pesan baru
        let message = Message {
            id: env.prng().gen::<u64>(), // Generate ID unik otomatis
            author: author,
            content: content,
        };
        
        messages.push_back(message);
        
        // Simpan kembali ke storage [cite: 381]
        env.storage().instance().set(&GUESTBOOK_DATA, &messages);
        
        String::from_str(&env, "Pesan berhasil disimpan di blockchain!")
    }
}

mod test;