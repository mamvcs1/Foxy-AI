//! Local-first persistence for FOXY AI.
//!
//! The PWA uses IndexedDB so conversations and editable memory survive reloads
//! and are not constrained by localStorage's small synchronous quota.

use serde::{Deserialize, Serialize};

const DATABASE_NAME: &str = "foxy-ai";
const DATABASE_VERSION: u32 = 1;
const CONVERSATIONS_STORE: &str = "conversations";
const MEMORIES_STORE: &str = "memories";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemoryItem {
    pub id: String,
    pub content: String,
    pub category: String,
    pub updated_at: i64,
}

#[derive(Serialize, Deserialize)]
struct ConversationSnapshot {
    id: String,
    messages: Vec<String>,
}

#[cfg(target_arch = "wasm32")]
async fn database() -> Result<rexie::Rexie, String> {
    use rexie::{ObjectStore, Rexie};

    Rexie::builder(DATABASE_NAME)
        .version(DATABASE_VERSION)
        .add_object_store(ObjectStore::new(CONVERSATIONS_STORE).key_path("id"))
        .add_object_store(ObjectStore::new(MEMORIES_STORE).key_path("id"))
        .build()
        .await
        .map_err(|error| format!("Could not open local database: {error}"))
}

/// Restore the active conversation from IndexedDB.
#[cfg(target_arch = "wasm32")]
pub async fn load_messages() -> Result<Vec<String>, String> {
    use rexie::TransactionMode;

    let db = database().await?;
    let transaction = db
        .transaction(&[CONVERSATIONS_STORE], TransactionMode::ReadOnly)
        .map_err(|error| error.to_string())?;
    let store = transaction
        .store(CONVERSATIONS_STORE)
        .map_err(|error| error.to_string())?;
    let value = store
        .get(serde_wasm_bindgen::to_value("active").map_err(|error| error.to_string())?)
        .await
        .map_err(|error| error.to_string())?;
    transaction
        .done()
        .await
        .map_err(|error| error.to_string())?;

    match value {
        Some(value) => {
            let snapshot: ConversationSnapshot =
                serde_wasm_bindgen::from_value(value).map_err(|error| error.to_string())?;
            Ok(snapshot.messages)
        }
        None => Ok(Vec::new()),
    }
}

/// Persist the active conversation as one atomic IndexedDB record.
#[cfg(target_arch = "wasm32")]
pub async fn save_messages(messages: Vec<String>) -> Result<(), String> {
    use rexie::TransactionMode;

    let db = database().await?;
    let transaction = db
        .transaction(&[CONVERSATIONS_STORE], TransactionMode::ReadWrite)
        .map_err(|error| error.to_string())?;
    let store = transaction
        .store(CONVERSATIONS_STORE)
        .map_err(|error| error.to_string())?;
    let snapshot = ConversationSnapshot {
        id: "active".to_string(),
        messages,
    };
    let value = serde_wasm_bindgen::to_value(&snapshot).map_err(|error| error.to_string())?;
    store
        .put(&value, None)
        .await
        .map_err(|error| error.to_string())?;
    transaction.done().await.map(|_| ()).map_err(|error| error.to_string())
}

/// Return all user-editable memory records.
#[cfg(target_arch = "wasm32")]
pub async fn list_memories() -> Result<Vec<MemoryItem>, String> {
    use rexie::TransactionMode;

    let db = database().await?;
    let transaction = db
        .transaction(&[MEMORIES_STORE], TransactionMode::ReadOnly)
        .map_err(|error| error.to_string())?;
    let store = transaction
        .store(MEMORIES_STORE)
        .map_err(|error| error.to_string())?;
    let values = store
        .get_all(None, None)
        .await
        .map_err(|error| error.to_string())?;
    transaction
        .done()
        .await
        .map_err(|error| error.to_string())?;

    values
        .into_iter()
        .map(|value| serde_wasm_bindgen::from_value(value).map_err(|error| error.to_string()))
        .collect()
}

/// Insert or update a memory record using its stable ID.
#[cfg(target_arch = "wasm32")]
pub async fn save_memory(memory: MemoryItem) -> Result<(), String> {
    use rexie::TransactionMode;

    let db = database().await?;
    let transaction = db
        .transaction(&[MEMORIES_STORE], TransactionMode::ReadWrite)
        .map_err(|error| error.to_string())?;
    let store = transaction
        .store(MEMORIES_STORE)
        .map_err(|error| error.to_string())?;
    let value = serde_wasm_bindgen::to_value(&memory).map_err(|error| error.to_string())?;
    store
        .put(&value, None)
        .await
        .map_err(|error| error.to_string())?;
    transaction.done().await.map(|_| ()).map_err(|error| error.to_string())
}

/// Delete one memory record by ID.
#[cfg(target_arch = "wasm32")]
pub async fn delete_memory(id: String) -> Result<(), String> {
    use rexie::TransactionMode;

    let db = database().await?;
    let transaction = db
        .transaction(&[MEMORIES_STORE], TransactionMode::ReadWrite)
        .map_err(|error| error.to_string())?;
    let store = transaction
        .store(MEMORIES_STORE)
        .map_err(|error| error.to_string())?;
    store
        .delete(serde_wasm_bindgen::to_value(&id).map_err(|error| error.to_string())?)
        .await
        .map_err(|error| error.to_string())?;
    transaction.done().await.map(|_| ()).map_err(|error| error.to_string())
}

// Native persistence is intentionally left behind the same API. A native
// repository adapter can replace these stubs when desktop/mobile becomes a
// delivery target; the current milestone is the browser PWA.
#[cfg(not(target_arch = "wasm32"))]
pub async fn load_messages() -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn save_messages(_messages: Vec<String>) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn list_memories() -> Result<Vec<MemoryItem>, String> {
    Ok(Vec::new())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn save_memory(_memory: MemoryItem) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn delete_memory(_id: String) -> Result<(), String> {
    Ok(())
}
