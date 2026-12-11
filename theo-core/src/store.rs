//! The encrypted store of one congregation: it turns a [`Directory`] (and the congregation's
//! details) into encrypted records in a `theo_db::Db`, and back.
//!
//! **Records.** Every collection (a `Directory` field, see `collections.rs`) is split into records:
//! - A list whose items all have a unique `id` becomes **one record per item**, plus one
//!   `#order` record with the order of the ids.
//! - Anything else (settings, sets, maps, lists without ids) is **one record** for the whole
//!   collection.
//!
//! Each record holds `CBOR({ "k": item key, "v": item })` (R-306), padded and encrypted with its
//! collection's key domain ([`theo_crypto::envelope`]). The AAD binds it to the congregation, the
//! collection, the record id and the version (R-304). The record id is
//! [`theo_crypto::RootKey::record_id`] of the collection and the item key, so it looks random and
//! stays the same on every save. A member without the root key gives a new item a random id;
//! everyone else learns it when they read the record.
//!
//! **Saving** writes only what changed since the last load or save, and deletes (tombstones) what
//! is gone, in batches of up to 100 (one request and one transaction each on a server). Saves never overlap: a save asked for while one runs is done right after it.
//!
//! **Opening** with the congregation password unwraps the root key (`vault`), the keyring and then
//! every record. A **member** (Cloud, 5.6) opens with only the domain keys of their grants
//! ([`Store::open_with_keys`]): records of other domains are left out, and never written or
//! deleted by that member. A full-access member can also open with the root key from their grant
//! ([`Store::open_with_root`]), without the password.
//!
//! **Keys change** when a member leaves (R-246): [`Store::rotate_domains`] makes new versions of
//! the domains they held (new writes use them), and [`Store::rotate_root`] replaces the root key
//! and the congregation password when they had full access.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};
use theo_crypto::envelope::{self, RecordContext};
use theo_crypto::{DomainId, DomainSecret, KdfParams, Keyring, RootKey, Vault};
use theo_db::{Db, DbError, KeyringEntry, NewRecord, RecordId, Write};

use crate::collections::{domain_of, DETAILS};
use crate::people::Directory;

/// The key of a collection kept as one record.
const WHOLE: &str = "";
/// The key of a split collection's order record.
const ORDER: &str = "#order";
/// Lists that every member writes, each only their own items (the server checks who wrote a
/// record): no `#order` record and no record for the empty list, which would belong to whoever
/// wrote them first. Their items come back ordered by key.
const OWN_ITEMS: &[&str] = &["own_absences"];

/// The format of the stored data. Raise it in a release that stores something an older release
/// would lose or misread when it saves (a new field, a new value of an enum): older apps then
/// refuse to open or save the congregation and ask to be updated, instead of damaging it. It is
/// kept in the details (`data_format`); data without it is format 0.
pub const DATA_FORMAT: u64 = 2;
const FORMAT_FIELD: &str = "data_format";

/// Takes the format out of the details (the app never sees it); refuses a newer format.
fn check_format(mut details: Value) -> Result<Value, StoreError> {
    let format = details.get(FORMAT_FIELD).and_then(Value::as_u64).unwrap_or(0);
    if format > DATA_FORMAT {
        return Err(StoreError::TooNew(format));
    }
    if let Some(o) = details.as_object_mut() {
        o.remove(FORMAT_FIELD);
    }
    Ok(details)
}

/// The details as stored: with this app's format.
fn with_format(details: &Value) -> Value {
    let mut d = details.clone();
    if let Some(o) = d.as_object_mut() {
        o.insert(FORMAT_FIELD.into(), DATA_FORMAT.into());
    }
    d
}

/// Why the store could not open or save.
#[derive(Clone, Debug, PartialEq)]
pub enum StoreError {
    /// The storage failed (also a conflict with another writer).
    Db(DbError),
    /// Wrong password, damaged data or a key problem.
    Crypto(theo_crypto::Error),
    /// The data does not fit the model.
    Data(String),
    /// There is no congregation in this database yet (or there is one already, for create).
    NoCongregation,
    /// There is already a congregation in this database.
    Exists,
    /// The data was saved by a newer app (its data format): update the app.
    TooNew(u64),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Db(e) => e.fmt(f),
            StoreError::Crypto(theo_crypto::Error::WrongPasswordOrDamaged) => f.write_str(&theo_i18n::tr("account-wrong-congregation-password")),
            StoreError::Crypto(e) => e.fmt(f),
            StoreError::Data(e) => f.write_str(&theo_i18n::tr!("account-data-unreadable", error = e.as_str())),
            StoreError::NoCongregation => f.write_str(&theo_i18n::tr("account-no-congregation-here")),
            StoreError::Exists => f.write_str(&theo_i18n::tr("account-congregation-exists")),
            StoreError::TooNew(_) => f.write_str(&theo_i18n::tr("account-data-too-new")),
        }
    }
}

impl std::error::Error for StoreError {}

impl StoreError {
    /// A failure that may pass by itself: no connection, a server that is busy or failing, a
    /// token that ran out, another writer at the same moment. Saving again later can work.
    pub fn may_pass(&self) -> bool {
        matches!(self, StoreError::Db(DbError::Unreachable(_) | DbError::Service(_) | DbError::Storage(_) | DbError::Auth(_) | DbError::Conflict { .. }))
    }
}

impl From<DbError> for StoreError {
    fn from(e: DbError) -> Self {
        StoreError::Db(e)
    }
}

impl From<theo_crypto::Error> for StoreError {
    fn from(e: theo_crypto::Error) -> Self {
        StoreError::Crypto(e)
    }
}

/// How many changes travel together ([`theo_db::Db::write_many`]: one request on a server).
const BATCH: usize = 100;

/// One change a save sends: a record to write (`plain`), or to delete (`plain` None).
struct Change {
    collection: String,
    key: String,
    id: RecordId,
    expected: Option<u64>,
    version: u64,
    plain: Option<Vec<u8>>,
    envelope: Vec<u8>,
}

/// What is known about a stored record.
#[derive(Clone, Debug)]
struct Cached {
    id: RecordId,
    version: u64,
    /// The CBOR plaintext last written or read (None for a tombstone).
    plain: Option<Vec<u8>>,
}

type Item = (String, String, Value);
/// A collection while it is put back together: (whole value, order, items by key).
type Parts = (Option<Value>, Option<Vec<String>>, BTreeMap<String, Value>);

/// An unlocked congregation's store. Dropping it drops the keys (R-309).
pub struct Store {
    db: Db,
    congregation_id: String,
    /// None for a member who opened with grants only.
    root: RefCell<Option<RootKey>>,
    keyring: RefCell<Keyring>,
    /// The collections this account may write (a Cloud member's membership); None: all.
    writable: RefCell<Option<BTreeSet<String>>>,
    cache: RefCell<BTreeMap<(String, String), Cached>>,
    saving: Cell<bool>,
    pending: RefCell<Option<(Value, Directory)>>,
    /// The database's change number up to which this store has read (`pull`).
    seen: Cell<u64>,
    /// Counts local changes ([`Store::touch`]): a pull that ran across one is not used.
    touched: Cell<u64>,
    /// Another device saved a newer data format while this one was open: no more saves.
    too_new: Cell<bool>,
    /// The last save failed in a way that may pass ([`StoreError::may_pass`]): changes made here
    /// are not stored yet, so a pull must not replace them with what is stored (D-100).
    unsaved: Cell<bool>,
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Store({}, {:?})", self.congregation_id, self.db)
    }
}

fn data(e: impl std::fmt::Display) -> StoreError {
    StoreError::Data(e.to_string())
}

fn item_key(v: &Value) -> Option<String> {
    match v.get("id")? {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// Splits the details and the directory into (collection, key, value) items.
fn split(details: &Value, dir: &Directory) -> Result<Vec<Item>, StoreError> {
    let mut out = vec![(DETAILS.to_string(), WHOLE.to_string(), details.clone())];
    let Value::Object(fields) = serde_json::to_value(dir).map_err(data)? else { return Err(data("the directory is not an object")) };
    for (collection, value) in fields {
        if OWN_ITEMS.contains(&collection.as_str()) {
            if let Value::Array(items) = value {
                out.extend(items.into_iter().filter_map(|v| item_key(&v).map(|k| (collection.clone(), k, v))));
            }
            continue;
        }
        let keys: Option<Vec<String>> = match &value {
            Value::Array(items) if !items.is_empty() => items.iter().map(item_key).collect(),
            _ => None,
        };
        match keys {
            Some(keys) if keys.iter().collect::<BTreeSet<_>>().len() == keys.len() => {
                let Value::Array(items) = value else { continue };
                out.push((collection.clone(), ORDER.into(), Value::from(keys.clone())));
                out.extend(keys.into_iter().zip(items).map(|(k, v)| (collection.clone(), k, v)));
            }
            _ => out.push((collection, WHOLE.into(), value)),
        }
    }
    Ok(out)
}

/// Puts items back together: (details, directory).
fn assemble(items: Vec<Item>) -> Result<(Value, Directory), StoreError> {
    let mut details = Value::Null;
    let mut by: BTreeMap<String, Parts> = BTreeMap::new();
    for (collection, key, value) in items {
        if collection == DETAILS {
            details = value;
            continue;
        }
        let e = by.entry(collection).or_default();
        match key.as_str() {
            WHOLE => e.0 = Some(value),
            ORDER => e.1 = serde_json::from_value(value).ok(),
            _ => {
                e.2.insert(key, value);
            }
        }
    }
    let mut fields = Map::new();
    for (collection, (whole, order, mut items)) in by {
        let value = match whole {
            Some(v) if items.is_empty() => v,
            _ => {
                // The order first; items it does not know (written elsewhere) after, by key.
                let mut list: Vec<Value> = order.unwrap_or_default().iter().filter_map(|k| items.remove(k)).collect();
                list.extend(items.into_values());
                Value::Array(list)
            }
        };
        fields.insert(collection, value);
    }
    let dir = serde_json::from_value(Value::Object(fields)).map_err(data)?;
    Ok((details, dir))
}

fn encode(key: &str, value: &Value) -> Result<Vec<u8>, StoreError> {
    let mut m = Map::new();
    m.insert("k".into(), Value::from(key));
    m.insert("v".into(), value.clone());
    let mut out = Vec::new();
    ciborium::into_writer(&Value::Object(m), &mut out).map_err(data)?;
    Ok(out)
}

fn decode(plain: &[u8]) -> Result<(String, Value), StoreError> {
    let v: Value = ciborium::from_reader(plain).map_err(data)?;
    let key = v.get("k").and_then(Value::as_str).ok_or_else(|| data("a record has no key"))?.to_string();
    Ok((key, v.get("v").cloned().unwrap_or(Value::Null)))
}

fn domain(collection: &str) -> Result<DomainId, StoreError> {
    domain_of(collection).ok_or_else(|| data(format!("the collection {collection} has no key domain")))
}

impl Store {
    fn ctx<'a>(&'a self, collection: &'a str, record_id: &'a str, version: u64) -> RecordContext<'a> {
        RecordContext { congregation_id: &self.congregation_id, collection, scope_id: "", record_id, version }
    }

    /// Creates a congregation in an empty database: the vault (root key under the password), the
    /// key domains (one version each), and the first save of `details` and `dir`.
    pub async fn create(db: Db, congregation_id: &str, password: &str, params: KdfParams, details: &Value, dir: &Directory) -> Result<Store, StoreError> {
        if db.read_header().await?.is_some() {
            return Err(StoreError::Exists);
        }
        let (vault, root) = Vault::create(congregation_id, password, params)?;
        db.write_header(&vault.to_bytes(), None).await?;
        let mut keyring = Keyring::new();
        for d in [DomainId::SCHEDULE, DomainId::PEOPLE, DomainId::REPORTS, DomainId::TERRITORIES] {
            let version = keyring.rotate(d)?;
            let public_key = keyring.get(d, version).map(|s| s.keys().public_key().to_bytes()).unwrap_or_default();
            let wrapped_secret = keyring.wrap_entry(&root, congregation_id, d, version)?;
            db.put_keyring(&KeyringEntry { domain: d.0, key_version: version, public_key, wrapped_secret }).await?;
        }
        let store = Store::new(db, congregation_id, Some(root), keyring);
        store.save(details.clone(), dir).await?;
        store.seen.set(store.db.last_seq().await?);
        Ok(store)
    }

    fn new(db: Db, congregation_id: &str, root: Option<RootKey>, keyring: Keyring) -> Store {
        Store {
            db,
            congregation_id: congregation_id.into(),
            root: RefCell::new(root),
            keyring: RefCell::new(keyring),
            writable: RefCell::new(None),
            cache: RefCell::new(BTreeMap::new()),
            saving: Cell::new(false),
            pending: RefCell::new(None),
            seen: Cell::new(0),
            touched: Cell::new(0),
            too_new: Cell::new(false),
            unsaved: Cell::new(false),
        }
    }

    /// Opens a congregation with its password: the store, the details and the directory.
    pub async fn open(db: Db, congregation_id: &str, password: &str) -> Result<(Store, Value, Directory), StoreError> {
        let header = db.read_header().await?.ok_or(StoreError::NoCongregation)?;
        let root = Vault::from_bytes(&header.bytes)?.unlock(congregation_id, password)?;
        Store::open_with_root(db, congregation_id, root).await
    }

    /// Opens a congregation with its root key (a full-access member's root grant): the keyring
    /// and every record, as with the password.
    pub async fn open_with_root(db: Db, congregation_id: &str, root: RootKey) -> Result<(Store, Value, Directory), StoreError> {
        let mut keyring = Keyring::new();
        for e in db.keyring().await? {
            keyring.unwrap_entry(&root, congregation_id, DomainId(e.domain), e.key_version, &e.wrapped_secret)?;
        }
        Store::new(db, congregation_id, Some(root), keyring).load().await
    }

    /// Opens a congregation with some of its domain keys only (a member's grants, 5.6): what is
    /// in other domains is left out of the directory, and this store never writes it.
    pub async fn open_with_keys(db: Db, congregation_id: &str, keys: Vec<(DomainId, u32, DomainSecret)>) -> Result<(Store, Value, Directory), StoreError> {
        let mut keyring = Keyring::new();
        for (domain, version, secret) in keys {
            keyring.insert(domain, version, secret);
        }
        Store::new(db, congregation_id, None, keyring).load().await
    }

    /// Reads and decrypts every record this store has keys for.
    async fn load(self) -> Result<(Store, Value, Directory), StoreError> {
        let store = self;
        let mut items = Vec::new();
        for r in store.db.changes(0).await? {
            store.seen.set(store.seen.get().max(r.seq));
            let hex = r.record_id.to_hex();
            if r.deleted {
                // The key of a tombstone is unknown; it is kept by id so a new item with the same
                // id names its version. (Its cache key is the id, which no live item uses.)
                store.cache.borrow_mut().insert((r.collection.clone(), format!("~{hex}")), Cached { id: r.record_id, version: r.version, plain: None });
                continue;
            }
            let readable = envelope::header(&r.envelope).is_ok_and(|h| store.keyring.borrow().get(h.domain, h.key_version).is_some());
            if !readable && !store.has_root() {
                // A domain this member holds no key for.
                continue;
            }
            let plain = envelope::open(&store.keyring.borrow(), &store.ctx(&r.collection, &hex, r.version), &r.envelope)?;
            let (key, value) = decode(&plain)?;
            store.cache.borrow_mut().insert((r.collection.clone(), key.clone()), Cached { id: r.record_id, version: r.version, plain: Some(plain.to_vec()) });
            items.push((r.collection, key, value));
        }
        let (details, dir) = assemble(items)?;
        let details = check_format(details)?;
        Ok((store, details, dir))
    }

    /// Is this the congregation password? (Unwraps the root key again; slow on purpose.)
    pub async fn password_ok(&self, password: &str) -> bool {
        match self.db.read_header().await {
            Ok(Some(h)) => Vault::from_bytes(&h.bytes).and_then(|v| v.unlock(&self.congregation_id, password)).is_ok(),
            _ => false,
        }
    }

    /// Copies this congregation into another, **empty** database (moving it between Local and
    /// Cloud, D-51): the same id, the same vault header (so the same congregation password) and
    /// the same keyring, and every record sealed again for the new database. Returns the store of
    /// the copy. Needs the root key. The source is not changed: delete it only once this succeeded.
    pub async fn copy_to(&self, target: Db, details: Value, dir: &Directory) -> Result<Store, StoreError> {
        let root = self.root.borrow().as_ref().map(|r| r.to_bytes()).ok_or(StoreError::Crypto(theo_crypto::Error::NoKey))?;
        if target.read_header().await?.is_some() {
            return Err(StoreError::Exists);
        }
        let header = self.db.read_header().await?.ok_or(StoreError::NoCongregation)?;
        // Bound to the congregation id, not to the database: copied as they are.
        for entry in self.db.keyring().await? {
            target.put_keyring(&entry).await?;
        }
        target.write_header(&header.bytes, None).await?;
        let copy = Store::new(target, &self.congregation_id, Some(RootKey::from_bytes(root.as_ref())?), self.keyring.borrow().clone());
        copy.save(details, dir).await?;
        // The announcements' files, as they are: the same congregation, record ids and keys.
        for f in dir.announcements.iter().filter_map(|a| a.file.as_ref()) {
            let Some(rid) = RecordId::from_hex(&f.id) else { continue };
            if let Some(r) = self.db.get(FILES, rid).await?.filter(|r| !r.deleted && r.version == 1) {
                copy.db.put(&NewRecord { collection: FILES, record_id: rid, scope_id: None, envelope: &r.envelope }, None).await?;
            }
        }
        copy.seen.set(copy.db.last_seq().await?);
        Ok(copy)
    }

    /// Opened with the congregation password (not only with a member's grants)?
    pub fn has_root(&self) -> bool {
        self.root.borrow().is_some()
    }

    /// Runs `f` with the root key, when this store has it (for example to grant it to a
    /// full-access member).
    pub fn with_root<R>(&self, f: impl FnOnce(&RootKey) -> R) -> Option<R> {
        self.root.borrow().as_ref().map(f)
    }

    /// Limits the collections this store writes (a Cloud member's `writes`); None: all. Changes
    /// to other collections stay on this device and are not sent (the server would refuse them).
    pub fn set_writable(&self, collections: Option<BTreeSet<String>>) {
        *self.writable.borrow_mut() = collections;
    }

    /// Makes a new key version of each domain (R-246): new writes use it. Records stay readable
    /// with the old versions, which stay in the keyring. Returns the new secrets, to grant them
    /// to the members who keep the domain. Needs the root key.
    pub async fn rotate_domains(&self, domains: &[DomainId]) -> Result<Vec<(DomainId, u32, DomainSecret)>, StoreError> {
        let mut out = Vec::new();
        for d in domains {
            let (entry, secret) = {
                let root = self.root.borrow();
                let root = root.as_ref().ok_or(StoreError::Crypto(theo_crypto::Error::NoKey))?;
                let mut keyring = self.keyring.borrow_mut();
                let version = keyring.rotate(*d)?;
                let secret = keyring.get(*d, version).cloned().ok_or(StoreError::Crypto(theo_crypto::Error::NoKey))?;
                let public_key = secret.keys().public_key().to_bytes();
                let wrapped_secret = keyring.wrap_entry(root, &self.congregation_id, *d, version)?;
                (KeyringEntry { domain: d.0, key_version: version, public_key, wrapped_secret }, (*d, version, secret))
            };
            self.db.put_keyring(&entry).await?;
            out.push(secret);
        }
        Ok(out)
    }

    /// Replaces the root key and the congregation password (R-246, when a full-access member
    /// leaves): a new vault, and every keyring entry wrapped again with the new root key. The
    /// domain keys stay. Whoever knew the old password and kept the old vault header can no
    /// longer unwrap the new keyring entries.
    pub async fn rotate_root(&self, new_password: &str, params: KdfParams) -> Result<(), StoreError> {
        if !self.has_root() {
            return Err(StoreError::Crypto(theo_crypto::Error::NoKey));
        }
        let header = self.db.read_header().await?.ok_or(StoreError::NoCongregation)?;
        let (vault, new_root) = Vault::create(&self.congregation_id, new_password, params)?;
        let entries: Vec<KeyringEntry> = {
            let keyring = self.keyring.borrow();
            keyring
                .versions()
                .map(|(d, v)| {
                    let public_key = keyring.get(d, v).map(|s| s.keys().public_key().to_bytes()).unwrap_or_default();
                    Ok(KeyringEntry { domain: d.0, key_version: v, public_key, wrapped_secret: keyring.wrap_entry(&new_root, &self.congregation_id, d, v)? })
                })
                .collect::<Result<_, theo_crypto::Error>>()?
        };
        // The keyring first: until the header changes, the old password still opens the old
        // header, but its root key no longer opens these entries; a failure here can be repeated.
        for e in &entries {
            self.db.put_keyring(e).await?;
        }
        self.db.write_header(&vault.to_bytes(), Some(header.version)).await?;
        *self.root.borrow_mut() = Some(new_root);
        Ok(())
    }

    /// The domain secrets this store holds for `domains`, every version (to give them to a new
    /// member through an invite bundle or a grant).
    pub fn domain_secrets(&self, domains: &[DomainId]) -> Vec<(DomainId, u32, DomainSecret)> {
        let keyring = self.keyring.borrow();
        keyring.versions().filter(|(d, _)| domains.contains(d)).filter_map(|(d, v)| keyring.get(d, v).map(|s| (d, v, s.clone()))).collect()
    }

    /// Changes the congregation password: only the vault header changes (6.2).
    pub async fn change_password(&self, current: &str, new: &str, params: KdfParams) -> Result<(), StoreError> {
        let header = self.db.read_header().await?.ok_or(StoreError::NoCongregation)?;
        let vault = Vault::from_bytes(&header.bytes)?;
        vault.unlock(&self.congregation_id, current)?;
        let changed = {
            let root = self.root.borrow();
            let root = root.as_ref().ok_or(StoreError::Crypto(theo_crypto::Error::NoKey))?;
            vault.change_password(&self.congregation_id, root, new, params)?
        };
        self.db.write_header(&changed.to_bytes(), Some(header.version)).await?;
        Ok(())
    }

    /// Tells the store that the data changed on this device and a save is coming. Call it right
    /// when the change is made (before the save runs): a [`Store::pull`] in progress is then not
    /// used, so it cannot bring back the data as it was before the change.
    pub fn touch(&self) {
        self.touched.set(self.touched.get().wrapping_add(1));
    }

    /// Reads what other devices (or tabs) changed since the last read: live updates. Returns the
    /// details and the whole directory when something changed, `None` when nothing did — or when
    /// this device has a change of its own being saved (the next pull reads it then). Records
    /// this store has no key for are left out, as when opening.
    pub async fn pull(&self) -> Result<Option<(Value, Directory)>, StoreError> {
        let before = self.touched.get();
        if self.saving.get() || self.pending.borrow().is_some() || self.unsaved.get() {
            return Ok(None);
        }
        let records = self.db.changes(self.seen.get()).await?;
        if self.touched.get() != before || self.saving.get() || self.pending.borrow().is_some() {
            // A change was made here while reading: the cache must keep matching it.
            return Ok(None);
        }
        let mut seen = self.seen.get();
        let mut changed = false;
        for r in records {
            seen = seen.max(r.seq);
            let hex = r.record_id.to_hex();
            let known = self.cache.borrow().iter().find(|((c, _), x)| *c == r.collection && x.id == r.record_id).map(|(k, x)| (k.clone(), x.version));
            if known.as_ref().is_some_and(|(_, v)| *v >= r.version) {
                // This store's own write, or one it already read.
                continue;
            }
            let mut cache = self.cache.borrow_mut();
            if let Some((key, _)) = &known {
                cache.remove(key);
            }
            if r.deleted {
                cache.insert((r.collection.clone(), format!("~{hex}")), Cached { id: r.record_id, version: r.version, plain: None });
                changed = true;
                continue;
            }
            let readable = envelope::header(&r.envelope).is_ok_and(|h| self.keyring.borrow().get(h.domain, h.key_version).is_some());
            if !readable {
                // A domain (or a newer key version) this device holds no key for.
                continue;
            }
            let Ok(plain) = envelope::open(&self.keyring.borrow(), &self.ctx(&r.collection, &hex, r.version), &r.envelope) else { continue };
            let Ok((key, _)) = decode(&plain) else { continue };
            cache.remove(&(r.collection.clone(), format!("~{hex}")));
            cache.insert((r.collection.clone(), key), Cached { id: r.record_id, version: r.version, plain: Some(plain.to_vec()) });
            changed = true;
        }
        self.seen.set(seen);
        if !changed {
            return Ok(None);
        }
        let items: Vec<Item> = self
            .cache
            .borrow()
            .iter()
            .filter_map(|((collection, _), c)| c.plain.as_deref().and_then(|p| decode(p).ok()).map(|(k, v)| (collection.clone(), k, v)))
            .collect();
        let (details, dir) = assemble(items)?;
        match check_format(details) {
            Ok(details) => Ok(Some((details, dir))),
            Err(e) => {
                // A newer app saved this congregation meanwhile: saving from here could lose
                // what it added.
                self.too_new.set(true);
                Err(e)
            }
        }
    }

    /// Saves the details and the directory: writes what changed, deletes what is gone. Returns
    /// how many records were written or deleted. While a save runs, a new one is queued and done
    /// right after (only the newest one).
    pub async fn save(&self, details: Value, dir: &Directory) -> Result<usize, StoreError> {
        if self.too_new.get() {
            return Err(StoreError::TooNew(DATA_FORMAT + 1));
        }
        *self.pending.borrow_mut() = Some((details, dir.clone()));
        if self.saving.get() {
            return Ok(0);
        }
        self.saving.set(true);
        let mut written = 0;
        let result = loop {
            let next = self.pending.borrow_mut().take();
            let Some((details, dir)) = next else { break Ok(written) };
            // A conflict means another writer (a device or a tab) changed some records: `write`
            // has read their current versions, so one more try writes over them (this device's
            // change wins for the records it changed). Without it every later save would fail.
            let mut tries = 0;
            let outcome = loop {
                match self.write(&with_format(&details), &dir).await {
                    Err(StoreError::Db(DbError::Conflict { .. })) if tries < 2 => tries += 1,
                    other => break other,
                }
            };
            match outcome {
                Ok(n) => written += n,
                Err(e) => break Err(e),
            }
        };
        self.saving.set(false);
        match &result {
            Ok(_) => self.unsaved.set(false),
            Err(e) if e.may_pass() => self.unsaved.set(true),
            Err(_) => {}
        }
        result
    }

    /// Changes made here that a failed save did not store yet (they are saved again later).
    pub fn unsaved(&self) -> bool {
        self.unsaved.get()
    }

    /// After a failed batch: reads the stored version of each record in it and updates the cache,
    /// so the next save expects the versions that are really stored.
    async fn resync(&self, batch: &[Change]) {
        for c in batch {
            let current = match self.db.get(&c.collection, c.id).await {
                Ok(r) => r,
                // Unreadable now: leave the cache; the next save tries again.
                Err(_) => continue,
            };
            let mut cache = self.cache.borrow_mut();
            let key = (c.collection.clone(), c.key.clone());
            let tombstone = (c.collection.clone(), format!("~{}", c.id.to_hex()));
            match current {
                None => {
                    cache.remove(&key);
                    cache.remove(&tombstone);
                }
                // This device's write went through: the same version and its own envelope (a
                // fresh nonce each time, so another writer's is never the same bytes).
                Some(r) if r.version == c.version && (if c.plain.is_some() { r.envelope == c.envelope } else { r.deleted }) => {
                    cache.remove(&tombstone);
                    match &c.plain {
                        Some(plain) => {
                            cache.insert(key, Cached { id: c.id, version: r.version, plain: Some(plain.clone()) });
                        }
                        None => {
                            cache.remove(&key);
                            cache.insert(tombstone, Cached { id: c.id, version: r.version, plain: None });
                        }
                    }
                }
                Some(r) if r.deleted => {
                    cache.remove(&key);
                    cache.insert(tombstone, Cached { id: c.id, version: r.version, plain: None });
                }
                Some(r) => {
                    // Another writer's version. An empty plaintext never equals a real one, so
                    // the next save writes (or deletes) this record again, over that version.
                    cache.remove(&tombstone);
                    cache.insert(key, Cached { id: c.id, version: r.version, plain: Some(Vec::new()) });
                }
            }
        }
    }

    /// Writes the details (with their format, [`with_format`]) and the directory.
    async fn write(&self, details: &Value, dir: &Directory) -> Result<usize, StoreError> {
        let items = split(details, dir)?;
        let mut live: BTreeSet<(String, String)> = BTreeSet::new();
        // Every change first (sealed), then sent in batches: one request each on a server.
        let mut changes: Vec<Change> = Vec::new();
        for (collection, key, value) in items {
            let domain = domain(&collection)?;
            let allowed = self.writable.borrow().as_ref().is_none_or(|w| w.contains(&collection));
            if self.keyring.borrow().current(domain).is_none() || !allowed {
                // A member without this domain, or without write access: not theirs to write.
                continue;
            }
            let plain = encode(&key, &value)?;
            let cache_key = (collection.clone(), key.clone());
            live.insert(cache_key);
            let known = self.cache.borrow().get(&(collection.clone(), key.clone())).cloned();
            // The id: the one already stored, else the one the root key gives, else a new random one.
            let derived = self.root.borrow().as_ref().map(|r| RecordId(r.record_id(&collection, &key)));
            let id = match (&known, derived) {
                (Some(c), _) => c.id,
                (None, Some(d)) => d,
                (None, None) => RecordId::random()?,
            };
            let cached = known.or_else(|| self.cache.borrow().get(&(collection.clone(), format!("~{}", id.to_hex()))).cloned());
            if cached.as_ref().and_then(|c| c.plain.as_ref()) == Some(&plain) {
                continue;
            }
            let expected = cached.as_ref().map(|c| c.version);
            let version = expected.map_or(1, |v| v + 1);
            let envelope = envelope::seal(&self.keyring.borrow(), domain, &self.ctx(&collection, &id.to_hex(), version), &plain)?;
            changes.push(Change { collection, key, id, expected, version, plain: Some(plain), envelope });
        }
        let writable = self.writable.borrow().clone();
        let gone: Vec<Change> = self
            .cache
            .borrow()
            .iter()
            .filter(|(k, c)| c.plain.is_some() && !live.contains(*k) && writable.as_ref().is_none_or(|w| w.contains(&k.0)))
            .map(|((collection, key), c)| Change { collection: collection.clone(), key: key.clone(), id: c.id, expected: Some(c.version), version: c.version + 1, plain: None, envelope: Vec::new() })
            .collect();
        changes.extend(gone);
        for batch in changes.chunks(BATCH) {
            let writes: Vec<Write> = batch
                .iter()
                .map(|c| match c.plain {
                    Some(_) => Write::Put(NewRecord { collection: &c.collection, record_id: c.id, scope_id: None, envelope: &c.envelope }, c.expected),
                    None => Write::Delete { collection: &c.collection, record_id: c.id, expected: c.expected.unwrap_or(0) },
                })
                .collect();
            let versions = match self.db.write_many(&writes).await {
                Ok(v) if v.len() == batch.len() && batch.iter().zip(&v).all(|(c, got)| *got == c.version) => v,
                Ok(_) => {
                    self.resync(batch).await;
                    return Err(StoreError::Db(DbError::Conflict { current: 0 }));
                }
                Err(e) => {
                    // Some writes may have been applied (the engines on this device apply them
                    // one by one): read back where each record is, so the cache matches again.
                    self.resync(batch).await;
                    return Err(StoreError::Db(e));
                }
            };
            let mut cache = self.cache.borrow_mut();
            for (c, got) in batch.iter().zip(versions) {
                let tombstone = (c.collection.clone(), format!("~{}", c.id.to_hex()));
                match &c.plain {
                    Some(plain) => {
                        cache.remove(&tombstone);
                        cache.insert((c.collection.clone(), c.key.clone()), Cached { id: c.id, version: got, plain: Some(plain.clone()) });
                    }
                    None => {
                        cache.remove(&(c.collection.clone(), c.key.clone()));
                        cache.insert(tombstone, Cached { id: c.id, version: got, plain: None });
                    }
                }
            }
        }
        Ok(changes.len())
    }

    /// Is a save running or waiting? File writes wait for it, so this device never sends two
    /// writes at the same time.
    pub fn busy(&self) -> bool {
        self.saving.get() || self.pending.borrow().is_some()
    }

    /// Stores a file (an announcement's attachment): one record of [`FILES`], sealed with the
    /// schedule domain like the announcements. Returns its id. Files are never part of the
    /// directory: a load or a pull does not read them (`theo_db::ON_DEMAND`).
    pub async fn put_file(&self, bytes: &[u8]) -> Result<String, StoreError> {
        if bytes.len() > MAX_FILE {
            return Err(data(theo_i18n::tr("meetings-announcement-file-too-big")));
        }
        let id = RecordId::random()?;
        let hex = id.to_hex();
        let envelope = envelope::seal(&self.keyring.borrow(), domain(FILES)?, &self.ctx(FILES, &hex, 1), bytes)?;
        self.db.put(&NewRecord { collection: FILES, record_id: id, scope_id: None, envelope: &envelope }, None).await?;
        Ok(hex)
    }

    /// A stored file, decrypted (None: gone).
    pub async fn get_file(&self, id: &str) -> Result<Option<Vec<u8>>, StoreError> {
        let Some(rid) = RecordId::from_hex(id) else { return Ok(None) };
        match self.db.get(FILES, rid).await? {
            Some(r) if !r.deleted => {
                let plain = envelope::open(&self.keyring.borrow(), &self.ctx(FILES, id, r.version), &r.envelope)?;
                Ok(Some(plain.to_vec()))
            }
            _ => Ok(None),
        }
    }

    /// Deletes a stored file (gone already is fine).
    pub async fn delete_file(&self, id: &str) -> Result<(), StoreError> {
        let Some(rid) = RecordId::from_hex(id) else { return Ok(()) };
        if let Some(r) = self.db.get(FILES, rid).await?.filter(|r| !r.deleted) {
            self.db.delete(FILES, rid, r.version).await?;
        }
        Ok(())
    }
}

/// The collection of announcement files ([`Store::put_file`]).
pub const FILES: &str = "files";
/// The biggest file (bytes): sealed and in base64 it stays under the server's record limit
/// (`$max_record`, 3 000 000 characters).
pub const MAX_FILE: usize = 1_500_000;

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams::MINIMUM;
    const CONG: &str = "cong-test";

    fn details() -> Value {
        serde_json::json!({ "name": "Riverside", "midweek": { "day": "Thursday", "time": "19:00" } })
    }

    #[test]
    fn a_congregation_round_trips_through_encrypted_records() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(30);
            let store = Store::create(db.clone(), CONG, "Blue-Lamp-7", FAST, &details(), &dir).await?;
            // Every record is ciphertext of its collection's domain; no plaintext names leak.
            let records = db.changes(0).await?;
            assert!(records.len() > dir.people.len());
            let first = dir.people.first().map(|p| p.last_name.clone()).unwrap_or_default();
            assert!(records.iter().all(|r| !String::from_utf8_lossy(&r.envelope).contains(&first)));
            drop(store);

            assert!(matches!(Store::open(db.clone(), CONG, "wrong").await, Err(StoreError::Crypto(theo_crypto::Error::WrongPasswordOrDamaged))));
            let (store, d, back) = Store::open(db.clone(), CONG, "Blue-Lamp-7").await?;
            assert_eq!(d, details());
            assert_eq!(back, dir);

            // Only changes are written: one person changed, one group removed.
            let mut changed = back.clone();
            if let Some(p) = changed.people.first_mut() {
                p.notes = Some("New note".into());
            }
            let removed = changed.groups.pop().map(|g| g.id);
            let n = store.save(d.clone(), &changed).await?;
            assert!((2..=4).contains(&n), "wrote {n}");
            assert_eq!(store.save(d.clone(), &changed).await?, 0);
            let (_, _, again) = Store::open(db.clone(), CONG, "Blue-Lamp-7").await?;
            assert_eq!(again, changed);
            assert!(removed.is_some_and(|g| !again.groups.iter().any(|x| x.id == g)));

            // A removed item can come back (its tombstone version is named).
            let (store, d, mut back) = Store::open(db.clone(), CONG, "Blue-Lamp-7").await?;
            back.groups = dir.groups.clone();
            store.save(d, &back).await?;
            let (_, _, again) = Store::open(db.clone(), CONG, "Blue-Lamp-7").await?;
            assert_eq!(again.groups, dir.groups);
            Ok(())
        })
    }

    #[test]
    fn the_password_changes_without_rewriting_records() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(10);
            let store = Store::create(db.clone(), CONG, "old", FAST, &details(), &dir).await?;
            let seq = db.last_seq().await?;
            assert!(store.password_ok("old").await && !store.password_ok("new").await);
            assert!(store.change_password("wrong", "new", FAST).await.is_err());
            store.change_password("old", "new", FAST).await?;
            assert_eq!(db.last_seq().await?, seq);
            assert!(Store::open(db.clone(), CONG, "old").await.is_err());
            let (_, _, back) = Store::open(db.clone(), CONG, "new").await?;
            assert_eq!(back, dir);
            // Another congregation id cannot open it (the vault is bound to it).
            assert!(Store::open(db, "cong-other", "new").await.is_err());
            Ok(())
        })
    }

    #[test]
    fn a_member_with_some_domains_reads_and_writes_only_those() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(12);
            let admin = Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            let keys = admin.domain_secrets(&[DomainId::SCHEDULE]);
            assert!(!keys.is_empty() && keys.iter().all(|(d, _, _)| *d == DomainId::SCHEDULE));

            // The member sees the schedule, not the people.
            let (member, d, mine) = Store::open_with_keys(db.clone(), CONG, keys).await?;
            assert!(!member.has_root());
            assert_eq!(d, details());
            assert!(mine.people.is_empty() && !dir.people.is_empty());
            assert_eq!(mine.duty_types, dir.duty_types);

            // Their change to the schedule is saved; the people they cannot read stay untouched.
            let mut changed = mine.clone();
            changed.events.clear();
            changed.duty_types.retain(|t| t.id != dir.duty_types.first().map(|f| f.id).unwrap_or_default());
            member.save(d.clone(), &changed).await?;
            let (_, _, back) = Store::open(db.clone(), CONG, "pw").await?;
            assert_eq!(back.people, dir.people);
            assert_eq!(back.duty_types, changed.duty_types);
            assert!(member.change_password("pw", "new", FAST).await.is_err());
            drop(admin);
            Ok(())
        })
    }

    #[test]
    fn keys_rotate_and_the_root_key_opens_without_the_password() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(10);
            let store = Store::create(db.clone(), CONG, "old", FAST, &details(), &dir).await?;
            let old_people = store.domain_secrets(&[DomainId::PEOPLE]);

            // A new version of people: new writes use it, old records stay readable.
            let new = store.rotate_domains(&[DomainId::PEOPLE]).await?;
            assert_eq!((new.len(), new[0].1), (1, 2));
            let mut changed = dir.clone();
            if let Some(p) = changed.people.first_mut() {
                p.notes = Some("after rotation".into());
            }
            store.save(details(), &changed).await?;
            // Someone with only the old people key cannot read the new write.
            let (_, _, old_view) = Store::open_with_keys(db.clone(), CONG, old_people).await?;
            assert!(old_view.people.len() < changed.people.len());

            // A new root key and password: the old password no longer opens it.
            store.rotate_root("new", FAST).await?;
            assert!(Store::open(db.clone(), CONG, "old").await.is_err());
            let (reopened, _, back) = Store::open(db.clone(), CONG, "new").await?;
            assert_eq!(back, changed);

            // The root key alone opens it too (a full-access member's grant).
            assert!(reopened.with_root(|r| r.record_id("people", "1")).is_some());
            let header = db.read_header().await?.ok_or(StoreError::NoCongregation)?;
            let root = Vault::from_bytes(&header.bytes)?.unlock(CONG, "new")?;
            let (_, _, again) = Store::open_with_root(db, CONG, root).await?;
            assert_eq!(again, changed);
            Ok(())
        })
    }

    #[test]
    fn a_second_writer_keeps_saving_after_a_conflict() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(10);
            Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            // Two tabs (or devices) open the same congregation.
            let (a, d, mut a_dir) = Store::open(db.clone(), CONG, "pw").await?;
            let (b, _, mut b_dir) = Store::open(db.clone(), CONG, "pw").await?;
            // Both change the first person: A saves first, so B's version is stale.
            if let Some(p) = a_dir.people.first_mut() {
                p.notes = Some("From A".into());
            }
            a.save(d.clone(), &a_dir).await?;
            if let Some(p) = b_dir.people.first_mut() {
                p.notes = Some("From B".into());
            }
            b.save(d.clone(), &b_dir).await?;
            // And B can still save other changes afterwards.
            b_dir.groups.pop();
            b.save(d.clone(), &b_dir).await?;
            let (_, _, back) = Store::open(db, CONG, "pw").await?;
            assert_eq!(back.people.first().and_then(|p| p.notes.clone()).as_deref(), Some("From B"));
            assert_eq!(back.groups, b_dir.groups);
            Ok(())
        })
    }

    #[test]
    fn data_of_a_newer_app_is_not_opened_or_overwritten() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(5);
            let store = Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            // The format is stored, and taken out again when opening.
            let (b, d, _) = Store::open(db.clone(), CONG, "pw").await?;
            assert_eq!(d, details());
            // A newer app saves: this app stops saving, and refuses to open it again.
            let mut newer = with_format(&details());
            if let Some(o) = newer.as_object_mut() {
                o.insert(FORMAT_FIELD.into(), (DATA_FORMAT + 1).into());
            }
            store.write(&newer, &dir).await?;
            assert_eq!(b.pull().await, Err(StoreError::TooNew(DATA_FORMAT + 1)));
            assert!(matches!(b.save(details(), &dir).await, Err(StoreError::TooNew(_))));
            assert!(matches!(Store::open(db.clone(), CONG, "pw").await, Err(StoreError::TooNew(_))));
            Ok(())
        })
    }

    #[test]
    fn changes_of_another_device_arrive_with_pull() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(10);
            Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            let (a, d, mut a_dir) = Store::open(db.clone(), CONG, "pw").await?;
            let (b, _, _) = Store::open(db.clone(), CONG, "pw").await?;
            assert!(b.pull().await?.is_none(), "nothing new yet");
            // A changes a person and removes a group.
            if let Some(p) = a_dir.people.first_mut() {
                p.notes = Some("From A".into());
            }
            let gone = a_dir.groups.pop().map(|g| g.id);
            a.save(d.clone(), &a_dir).await?;
            assert!(a.pull().await?.is_none(), "its own changes are not news");
            // B reads them, then changes something else: A's changes stay.
            let (_, pulled) = b.pull().await?.ok_or_else(|| StoreError::Data("nothing pulled".into()))?;
            assert_eq!(pulled.people.first().and_then(|p| p.notes.clone()).as_deref(), Some("From A"));
            assert!(gone.is_some_and(|g| pulled.groups.iter().all(|x| x.id != g)));
            let mut b_dir = pulled;
            if let Some(p) = b_dir.people.get_mut(1) {
                p.notes = Some("From B".into());
            }
            b.save(d.clone(), &b_dir).await?;
            let (_, _, back) = Store::open(db.clone(), CONG, "pw").await?;
            assert_eq!(back.people.first().and_then(|p| p.notes.clone()).as_deref(), Some("From A"));
            assert_eq!(back.people.get(1).and_then(|p| p.notes.clone()).as_deref(), Some("From B"));
            assert_eq!(back.groups, a_dir.groups);
            // A pull across a change made here is not used.
            b.touch();
            let _ = b.pull().await?;
            Ok(())
        })
    }

    #[test]
    fn a_member_writes_only_their_collections() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(10);
            let store = Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            store.set_writable(Some(["events".to_string()].into_iter().collect()));
            let mut changed = dir.clone();
            changed.events.clear();
            changed.groups.clear();
            store.save(details(), &changed).await?;
            let (_, _, back) = Store::open(db, CONG, "pw").await?;
            assert!(back.events.is_empty());
            assert_eq!(back.groups, dir.groups);
            Ok(())
        })
    }

    #[test]
    fn a_congregation_moves_to_another_database_with_the_same_password() -> Result<(), StoreError> {
        pollster::block_on(async {
            let from = Db::open(theo_db::DbConfig::Memory).await?;
            let to = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(20);
            let store = Store::create(from.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            let mut changed = dir.clone();
            changed.events.clear();
            let copy = store.copy_to(to.clone(), details(), &changed).await?;
            assert!(copy.has_root());
            // The copy opens with the same password and holds the data given to it.
            let (_, d, back) = Store::open(to.clone(), CONG, "pw").await?;
            assert_eq!((d, back), (details(), changed.clone()));
            assert!(Store::open(to.clone(), CONG, "other").await.is_err());
            // A database that already holds a congregation is refused; the source is unchanged.
            assert!(matches!(store.copy_to(to, details(), &dir).await, Err(StoreError::Exists)));
            let (_, _, source) = Store::open(from, CONG, "pw").await?;
            assert_eq!(source, dir);
            Ok(())
        })
    }

    #[test]
    fn the_order_of_lists_is_kept() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let mut dir = crate::demo::demo_directory(12);
            dir.people.reverse();
            let store = Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            dir.people.swap(0, 1);
            store.save(details(), &dir).await?;
            let (_, _, back) = Store::open(db, CONG, "pw").await?;
            assert_eq!(back.people.iter().map(|p| p.id).collect::<Vec<_>>(), dir.people.iter().map(|p| p.id).collect::<Vec<_>>());
            Ok(())
        })
    }

    #[test]
    fn files_are_sealed_and_read_only_when_asked() -> Result<(), StoreError> {
        pollster::block_on(async {
            let db = Db::open(theo_db::DbConfig::Memory).await?;
            let dir = crate::demo::demo_directory(5);
            let store = Store::create(db.clone(), CONG, "pw", FAST, &details(), &dir).await?;
            let bytes = b"%PDF-1.7 a secret notice".to_vec();
            let id = store.put_file(&bytes).await?;
            // Stored sealed, and never part of the changes (so never loaded with the directory).
            let rid = RecordId::from_hex(&id).ok_or(StoreError::NoCongregation)?;
            let stored = db.get(FILES, rid).await?.ok_or(StoreError::NoCongregation)?;
            assert!(!String::from_utf8_lossy(&stored.envelope).contains("secret"));
            assert!(db.changes(0).await?.iter().all(|r| r.collection != FILES));
            let (other, _, back) = Store::open(db.clone(), CONG, "pw").await?;
            assert_eq!(back, dir);
            assert_eq!(other.get_file(&id).await?, Some(bytes.clone()));
            // Moving the congregation takes the file along.
            let mut with_file = back.clone();
            with_file.announcements.push(crate::announcements::Announcement {
                id: 1,
                title: "Notice".into(),
                description: None,
                from: "2026-01-01".into(),
                to: None,
                file: Some(crate::announcements::FileRef { id: id.clone(), name: "n.pdf".into(), mime: "application/pdf".into(), size: 24 }),
            });
            let moved = other.copy_to(Db::open(theo_db::DbConfig::Memory).await?, details(), &with_file).await?;
            assert_eq!(moved.get_file(&id).await?, Some(bytes));
            other.delete_file(&id).await?;
            assert_eq!(store.get_file(&id).await?, None);
            assert!(store.put_file(&vec![0; MAX_FILE + 1]).await.is_err());
            Ok(())
        })
    }
}

