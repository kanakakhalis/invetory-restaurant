
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data yang akan menyimpan item bahan baku/inventaris
#[contracttype]
#[derive(Clone, Debug)]
pub struct InventoryItem {
    id: u64,
    name: String,       // Contoh: "Beras", "Daging Ayam"
    quantity: u32,      // Contoh: 50, 10
    unit: String,       // Contoh: "Kg", "Liter", "Pcs"
}

// Storage key untuk data inventaris restoran (Maksimal 9 karakter untuk symbol_short)
const INVENTORY_DATA: Symbol = symbol_short!("INV_DATA");

#[contract]
pub struct InventoryContract;

#[contractimpl]
impl InventoryContract {
    // Fungsi untuk melihat semua daftar inventaris
    pub fn get_inventory(env: Env) -> Vec<InventoryItem> {
        // 1. ambil data inventaris dari storage
        return env.storage().instance().get(&INVENTORY_DATA).unwrap_or(Vec::new(&env));
    }

    // Fungsi untuk mendaftarkan bahan baku/item baru
    pub fn add_item(env: Env, name: String, quantity: u32, unit: String) -> String {
        // 1. ambil data inventaris dari storage
        let mut inventory: Vec<InventoryItem> = env.storage().instance().get(&INVENTORY_DATA).unwrap_or(Vec::new(&env));
        
        // 2. Buat object item baru
        let item = InventoryItem {
            id: env.prng().gen::<u64>(),
            name: name,
            quantity: quantity,
            unit: unit,
        };
        
        // 3. tambahkan item baru ke inventaris lama
        inventory.push_back(item);
        
        // 4. simpan inventaris ke storage
        env.storage().instance().set(&INVENTORY_DATA, &inventory);
        
        return String::from_str(&env, "Item berhasil ditambahkan ke inventaris");
    }

    // Fungsi untuk memperbarui jumlah stok bahan baku (Sangat penting untuk inventory)
    pub fn update_quantity(env: Env, id: u64, new_quantity: u32) -> String {
        let mut inventory: Vec<InventoryItem> = env.storage().instance().get(&INVENTORY_DATA).unwrap_or(Vec::new(&env));

        for i in 0..inventory.len() {
            let mut item = inventory.get(i).unwrap();
            if item.id == id {
                // Update jumlah stok
                item.quantity = new_quantity;
                
                // Simpan kembali item yang sudah diupdate ke dalam Vector
                inventory.set(i, item);
                env.storage().instance().set(&INVENTORY_DATA, &inventory);
                
                return String::from_str(&env, "Stok bahan baku berhasil diperbarui");
            }
        }

        return String::from_str(&env, "Item tidak ditemukan");
    }

    // Fungsi untuk menghapus item dari daftar inventaris berdasarkan id
    pub fn remove_item(env: Env, id: u64) -> String {
        // 1. ambil data inventaris dari storage 
        let mut inventory: Vec<InventoryItem> = env.storage().instance().get(&INVENTORY_DATA).unwrap_or(Vec::new(&env));

        // 2. cari index item yang akan dihapus menggunakan perulangan
        for i in 0..inventory.len() {
            if inventory.get(i).unwrap().id == id {
                inventory.remove(i);

                env.storage().instance().set(&INVENTORY_DATA, &inventory);
                return String::from_str(&env, "Berhasil menghapus item dari inventaris");
            }
        }

        return String::from_str(&env, "Item tidak ditemukan")
    }
}

mod test;