//! Configuration : défauts, validation, blob NVS du schéma 15, migrations des
//! schémas 1 à 14, écriture alternée des deux emplacements.
//!
//! `vectors/config_blobs.txt` vient du vrai compilateur C sur les structures
//! de `config.cpp` (voir `vectors/gen_config_blobs.sh`) ; ses blobs sont ceux
//! des anciens schémas, que le schéma 15 migre.

#![allow(clippy::field_reassign_with_default)]

use screen_core::config::{
    CONFIG_SCHEMA_VERSION, Config, ConfigManager, ConfigStatus, ConfigStore, MemoryConfigStore,
    Slot, blob_size, encode_blob, profile_with_stop_lead, profile_with_target_weight, validate,
};

const BLOBS: &str = include_str!("vectors/config_blobs.txt");

fn hex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

fn blob(version: &str, slot: &str) -> Vec<u8> {
    BLOBS
        .lines()
        .find_map(|line| {
            let mut parts = line.split(' ');
            (parts.next() == Some(version) && parts.next() == Some(slot))
                .then(|| hex(parts.next().unwrap()))
        })
        .unwrap_or_else(|| panic!("{version} {slot}"))
}

fn store_with(version: &str) -> MemoryConfigStore {
    MemoryConfigStore {
        a: Some(blob(version, "a")),
        b: Some(blob(version, "b")),
        ..MemoryConfigStore::default()
    }
}

fn put_u16(out: &mut [u8], at: usize, v: u16) {
    out[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put_u32(out: &mut [u8], at: usize, v: u32) {
    out[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn put_f32(out: &mut [u8], at: usize, v: f32) {
    out[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn fix_checksum(out: &mut [u8]) {
    let end = out.len() - 4;
    let mut hash: u32 = 2_166_136_261;
    for &b in &out[..end] {
        hash = (hash ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    out[end..].copy_from_slice(&hash.to_le_bytes());
}

#[test]
fn defaults() {
    let c = Config::default();
    assert_eq!((c.version, c.revision), (15, 0));
    assert!(c.heating_enabled);
    assert_eq!(c.brew_preheat_time_s, 2.5);
    assert_eq!(c.brew_pump_max_pct, 60);
    assert_eq!(
        (c.purge_pump_pct, c.purge_max_s, c.standby_after_s),
        (100, 20, 1800)
    );
    assert!(!c.scace_enabled);
    assert_eq!(*c.profile, brew::default_profile());
    assert_eq!(c.brew_temperature_c(), 90.0);
    assert_eq!(validate(&c), None);
}

#[test]
fn validation_bounds_and_steps() {
    let ok = |edit: &dyn Fn(&mut Config)| {
        let mut c = Config::default();
        edit(&mut c);
        validate(&c)
    };
    assert_eq!(ok(&|c| c.version = 14), Some("version"));
    assert_eq!(
        ok(&|c| c.brew_preheat_time_s = 15.5),
        Some("heating.brew_preheat_time_s")
    );
    assert_eq!(ok(&|c| c.brew_preheat_time_s = 0.0), None);
    assert_eq!(ok(&|c| c.brew_pump_max_pct = 10), Some("brew.pump_max_pct"));
    assert_eq!(ok(&|c| c.brew_pump_max_pct = 12), Some("brew.pump_max_pct"));
    assert_eq!(
        ok(&|c| c.brew_pump_max_pct = 105),
        Some("brew.pump_max_pct")
    );
    assert_eq!(ok(&|c| c.brew_pump_max_pct = 15), None);
    assert_eq!(ok(&|c| c.brew_pump_max_pct = 100), None);
    assert_eq!(ok(&|c| c.purge_pump_pct = 15), Some("purge.pump_pct"));
    assert_eq!(ok(&|c| c.purge_pump_pct = 57), None);
    assert_eq!(ok(&|c| c.purge_max_s = 7), Some("purge.max_s"));
    assert_eq!(ok(&|c| c.purge_max_s = 65), Some("purge.max_s"));
    assert_eq!(ok(&|c| c.standby_after_s = 400), Some("ui.standby_after_s"));
    assert_eq!(ok(&|c| c.standby_after_s = 300), None);
    assert_eq!(
        ok(&|c| std::sync::Arc::make_mut(&mut c.profile).name.clear()),
        Some("profile")
    );
}

#[test]
fn the_blob_has_the_fixed_size_and_round_trips() {
    assert_eq!(blob_size(), 4 + 24 + brew::PROFILE_BLOB_LEN + 4);
    let mut c = Config::default();
    c.revision = 7;
    c.heating_enabled = false;
    c.brew_preheat_time_s = 4.5;
    c.brew_pump_max_pct = 75;
    c.scace_enabled = true;
    std::sync::Arc::make_mut(&mut c.profile).name = "turbo".into();
    let bytes = encode_blob(&c);
    assert_eq!(bytes.len(), blob_size());
    let mut store = MemoryConfigStore {
        a: Some(bytes),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(report.found && !report.migrated && !report.profile_reset);
    assert_eq!(*manager.get(), c);
    assert_eq!(store.writes, 0);
}

#[test]
fn an_invalid_stored_profile_becomes_the_default_profile() {
    let mut c = Config::default();
    c.revision = 5;
    c.brew_pump_max_pct = 80;
    let mut bytes = encode_blob(&c);
    // Premier octet du profil codé : la version du codage.
    bytes[4 + 24] = 99;
    fix_checksum(&mut bytes);
    let mut store = MemoryConfigStore {
        a: Some(bytes),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(report.found && report.profile_reset && !report.persist_failed);
    assert_eq!(*manager.get().profile, brew::default_profile());
    assert_eq!(manager.get().brew_pump_max_pct, 80);
    // Réécrit sur `b`, relu sans réinitialisation.
    assert_eq!(store.writes, 1);
    let (_, report) = ConfigManager::init(&mut store);
    assert!(report.found && !report.profile_reset);
}

#[test]
fn set_profile_validates_persists_and_skips_a_no_op() {
    let mut store = MemoryConfigStore::default();
    let (mut manager, _) = ConfigManager::init(&mut store);
    let mut profile = brew::default_profile();
    assert_eq!(
        manager.set_profile(&mut store, &profile).status,
        ConfigStatus::Ok
    );
    assert_eq!((manager.get().revision, store.writes), (1, 1));
    profile.stop_lead_g = 1.5;
    assert_eq!(
        manager.set_profile(&mut store, &profile).status,
        ConfigStatus::Ok
    );
    assert_eq!((manager.get().revision, store.writes), (2, 2));
    assert_eq!(manager.get().profile.stop_lead_g, 1.5);
    profile.name.clear();
    let r = manager.set_profile(&mut store, &profile);
    assert_eq!(
        (r.status, r.field),
        (ConfigStatus::InvalidValue, Some("profile"))
    );
    store.fail_writes = true;
    profile.name = "x".into();
    let r = manager.set_profile(&mut store, &profile);
    assert_eq!(
        (r.status, r.field),
        (ConfigStatus::StorageError, Some("nvs"))
    );
    assert_eq!(manager.get().profile.name, "single espresso");
}

#[test]
fn target_weight_edits_weight_and_ratio_exits_equal_to_the_old_target() {
    use brew::{Exit, Measure, Op};
    let base = brew::default_profile();
    let old = base.target_weight_g().unwrap();
    let edited = profile_with_target_weight(&base, 30.0).unwrap();
    assert_eq!(edited.target_weight_g(), Some(30.0));
    // Une condition au poids plus petite (la goutte) ne bouge pas.
    let mut p = base.clone();
    p.dose_g = Some(10.0);
    let last = p.phases.last_mut().unwrap();
    last.exits.retain(|e| e.measure != Measure::Weight);
    last.exits.push(Exit {
        measure: Measure::Ratio,
        op: Op::Gte,
        value: old / 10.0,
    });
    p.phases[1].exits.push(Exit {
        measure: Measure::Weight,
        op: Op::Gte,
        value: 3.0,
    });
    let edited = profile_with_target_weight(&p, 40.0).unwrap();
    let ratio = edited
        .phases
        .last()
        .unwrap()
        .exits
        .iter()
        .find(|e| e.measure == Measure::Ratio)
        .unwrap();
    assert_eq!(ratio.value, 4.0);
    assert_eq!(edited.phases[1].exits.last().unwrap().value, 3.0);
    assert_eq!(edited.target_weight_g(), Some(40.0));
    // Bornes et pas.
    assert!(profile_with_target_weight(&base, 9.5).is_none());
    assert!(profile_with_target_weight(&base, 100.5).is_none());
    assert!(profile_with_target_weight(&base, 20.25).is_none());
    assert!(profile_with_target_weight(&base, f32::NAN).is_none());
    assert_eq!(profile_with_stop_lead(&base, 2.0).unwrap().stop_lead_g, 2.0);
    assert!(profile_with_stop_lead(&base, 20.5).is_none());
    assert!(profile_with_stop_lead(&base, 1.25).is_none());
}

#[test]
fn v10_blobs_from_the_c_compiler_migrate_to_the_default_profile() {
    for (revision, heating, scace, slot) in [(3, true, false, "a"), (4, false, true, "b")] {
        let mut store = MemoryConfigStore {
            a: Some(blob("v10", slot)),
            ..MemoryConfigStore::default()
        };
        let (manager, report) = ConfigManager::init(&mut store);
        assert!(report.found && report.migrated);
        let mut expected = Config::default();
        expected.revision = revision;
        expected.heating_enabled = heating;
        expected.scace_enabled = scace;
        expected.brew_pump_max_pct = 100;
        assert_eq!(*manager.get(), expected);
        // Écrite au schéma 15, relue telle quelle.
        assert_eq!(store.writes, 1);
        let (again, report) = ConfigManager::init(&mut store);
        assert!(report.found && !report.migrated);
        assert_eq!(*again.get(), expected);
    }
}

#[test]
fn v10_load_picks_the_highest_revision() {
    let mut store = store_with("v10");
    let (manager, report) = ConfigManager::init(&mut store);
    let c = manager.get();
    assert_eq!(c.revision, 4);
    assert!(c.scace_enabled && !c.heating_enabled);
    assert!(report.found && report.migrated && !report.normalized);
    assert_eq!(store.writes, 1);
}

/// Machine des schémas 13 et 14 (20 octets), puis `records`.
fn profiled_blob(version: u16, revision: u32, active: u8, records: &[Vec<u8>]) -> Vec<u8> {
    let record = records[0].len();
    let mut out = vec![0u8; 4 + 20 + 4 * record + 4];
    out[0..4].copy_from_slice(&0x4346_4731u32.to_le_bytes());
    put_u16(&mut out, 4, version);
    put_u32(&mut out, 8, revision);
    out[12] = 1; // heating_enabled
    out[13] = 70; // purge_pump_pct
    put_u16(&mut out, 14, 25); // purge_max_s
    if version == 12 || version == 11 {
        put_u16(&mut out, 16, 240); // dim_after_s
        put_u16(&mut out, 18, 900); // standby_after_s
        out[20] = 1; // scace_enabled
        out[21] = active;
        out[22] = records.len() as u8;
    } else {
        put_u16(&mut out, 16, 900);
        out[18] = 1;
        out[19] = active;
        out[20] = records.len() as u8;
    }
    for (i, r) in records.iter().enumerate() {
        let at = 24 + i * record;
        out[at..at + record].copy_from_slice(r);
    }
    fix_checksum(&mut out);
    out
}

/// Enregistrement de profil des schémas 13 et 14 : 64 octets de textes puis
/// les champs ; le schéma 14 ajoute la cible de débit (44 octets), le 13 non.
fn record_v13_v14(name: &str, pump: u8, preheat: f32, with_flow: bool) -> Vec<u8> {
    let mut r = vec![0u8; if with_flow { 108 } else { 104 }];
    r[..name.len()].copy_from_slice(name.as_bytes());
    let f = 64;
    r[f] = name.len() as u8;
    r[f + 2] = pump;
    r[f + 3] = 100;
    r[f + 4] = 1;
    r[f + 5] = 35;
    put_u16(&mut r, f + 6, 28);
    put_u16(&mut r, f + 8, 10);
    put_u16(&mut r, f + 10, 4);
    put_f32(&mut r, f + 12, 8.0);
    put_f32(&mut r, f + 16, 36.0);
    put_f32(&mut r, f + 20, 9.0);
    put_f32(&mut r, f + 24, 90.0);
    put_f32(&mut r, f + 28, preheat);
    put_f32(&mut r, f + 32, 1.0);
    put_f32(&mut r, f + 36, 1.0);
    if with_flow {
        put_f32(&mut r, f + 40, 1.3);
    }
    r
}

#[test]
fn v14_keeps_the_globals_and_takes_preheat_and_ceiling_from_the_active_profile() {
    let records = [
        record_v13_v14("first", 100, 2.5, true),
        record_v13_v14("second", 85, 7.5, true),
    ];
    let mut store = MemoryConfigStore {
        a: Some(profiled_blob(14, 9, 1, &records)),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(report.found && report.migrated && !report.normalized);
    let mut expected = Config::default();
    expected.revision = 9;
    expected.brew_preheat_time_s = 7.5;
    expected.brew_pump_max_pct = 85;
    expected.purge_pump_pct = 70;
    expected.purge_max_s = 25;
    expected.standby_after_s = 900;
    expected.scace_enabled = true;
    assert_eq!(*manager.get(), expected);
    assert_eq!(manager.get().profile.name, "single espresso");
    assert_eq!(store.writes, 1);
    let (again, report) = ConfigManager::init(&mut store);
    assert!(report.found && !report.migrated);
    assert_eq!(*again.get(), expected);
}

#[test]
fn v13_and_v12_migrate_the_same_way() {
    let r13 = [record_v13_v14("only", 90, 3.0, false)];
    let mut store = MemoryConfigStore {
        a: Some(profiled_blob(13, 4, 0, &r13)),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(report.found && report.migrated);
    assert_eq!(
        (
            manager.get().revision,
            manager.get().brew_pump_max_pct,
            manager.get().brew_preheat_time_s
        ),
        (4, 90, 3.0)
    );
    let mut store = MemoryConfigStore {
        a: Some(profiled_blob(12, 6, 0, &r13)),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(report.found && report.migrated);
    let c = manager.get();
    assert_eq!(
        (c.revision, c.standby_after_s, c.scace_enabled),
        (6, 900, true)
    );
}

#[test]
fn v14_with_an_invalid_active_index_is_ignored() {
    let records = [record_v13_v14("only", 90, 3.0, true)];
    let mut store = MemoryConfigStore {
        a: Some(profiled_blob(14, 4, 3, &records)),
        ..MemoryConfigStore::default()
    };
    let (_, report) = ConfigManager::init(&mut store);
    assert!(!report.found);
}

#[test]
fn the_highest_revision_wins_and_a_wins_ties() {
    let mut low = Config::default();
    low.revision = 3;
    low.purge_max_s = 30;
    let mut high = Config::default();
    high.revision = 4;
    let mut store = MemoryConfigStore {
        a: Some(encode_blob(&low)),
        b: Some(encode_blob(&high)),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert_eq!(manager.get().revision, 4);
    assert_eq!(manager.get().purge_max_s, 20);
    assert!(report.found && !report.migrated);
    assert_eq!(store.writes, 0);
    high.revision = 3;
    store.b = Some(encode_blob(&high));
    let (manager, _) = ConfigManager::init(&mut store);
    assert_eq!(manager.get().purge_max_s, 30);
}

#[test]
fn fresh_store_writes_defaults_with_revision_one() {
    let mut store = MemoryConfigStore::default();
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(!report.found && !report.persist_failed);
    let mut expected = Config::default();
    expected.revision = 1;
    assert_eq!(*manager.get(), expected);
    assert_eq!(store.writes, 1);
    assert_eq!(store.a.as_deref(), Some(encode_blob(&expected).as_slice()));
}

#[test]
fn damaged_slots_are_ignored() {
    let mut good = encode_blob(&Config::default());
    let mut bad_checksum = good.clone();
    bad_checksum[10] ^= 0xFF;
    let truncated = good[..good.len() - 1].to_vec();
    good[0] ^= 1;
    let mut store = MemoryConfigStore {
        a: Some(bad_checksum),
        b: Some(truncated),
        ..MemoryConfigStore::default()
    };
    let (_, report) = ConfigManager::init(&mut store);
    assert!(!report.found);
    let mut store = MemoryConfigStore {
        a: Some(good),
        ..MemoryConfigStore::default()
    };
    let (_, report) = ConfigManager::init(&mut store);
    assert!(!report.found);
}

fn migrated(version: &str) -> (Config, bool) {
    let mut store = store_with(version);
    let (manager, report) = ConfigManager::init(&mut store);
    assert!(report.found && report.migrated, "{version}");
    assert_eq!(store.writes, 1);
    (manager.get().clone(), report.heating_disabled_by_migration)
}

/// Réglages globaux communs aux blobs d'essai, emplacement `b` (révision 6).
fn common_expected() -> Config {
    let mut c = Config::default();
    c.revision = 6;
    c.brew_pump_max_pct = 90;
    c.purge_pump_pct = 70;
    c.purge_max_s = 25;
    c.standby_after_s = 900;
    c
}

#[test]
fn migrate_v9_v8_v7_keep_the_preheat() {
    for version in ["v9", "v8", "v7"] {
        let (c, disabled) = migrated(version);
        let mut e = common_expected();
        e.brew_preheat_time_s = 4.5;
        assert_eq!(c, e, "{version}");
        assert!(!disabled);
    }
}

#[test]
fn migrate_v6_has_no_preheat() {
    let (c, disabled) = migrated("v6");
    assert_eq!(c, common_expected());
    assert!(!disabled);
}

#[test]
fn migrate_v5_to_v1_disable_heating_until_confirmed() {
    for version in ["v5", "v4", "v3", "v2", "v1"] {
        let (c, disabled) = migrated(version);
        let mut e = common_expected();
        e.heating_enabled = false;
        assert_eq!(c, e, "{version}");
        assert!(disabled);
    }
}

#[test]
fn a_ceiling_below_the_floor_is_raised() {
    let mut c = Config::default();
    c.revision = 9;
    c.brew_pump_max_pct = 5;
    let mut store = MemoryConfigStore {
        a: Some(encode_blob(&c)),
        ..MemoryConfigStore::default()
    };
    let (manager, report) = ConfigManager::init(&mut store);
    assert_eq!(manager.get().brew_pump_max_pct, 15);
    assert!(report.normalized && !report.migrated);
    assert_eq!(store.writes, 1);
    assert!(store.b.is_some());
}

#[test]
fn apply_validates_and_alternates_slots() {
    let mut store = MemoryConfigStore::default();
    let (mut manager, _) = ConfigManager::init(&mut store);
    let mut next = manager.get().clone();
    next.purge_max_s = 30;

    let r = manager.apply(&mut store, &next, 0);
    assert_eq!(
        (r.status, r.field),
        (ConfigStatus::StaleRevision, Some("revision"))
    );
    let r = manager.apply(&mut store, &next, 1);
    assert_eq!(r.status, ConfigStatus::Ok);
    assert_eq!((manager.get().revision, manager.get().purge_max_s), (2, 30));
    let slot_revision = |blob: &Option<Vec<u8>>| {
        let mut s = MemoryConfigStore::default();
        s.a = blob.clone();
        ConfigManager::init(&mut s).0.get().revision
    };
    assert_eq!(slot_revision(&store.b), 2);
    next.purge_max_s = 35;
    assert_eq!(manager.apply(&mut store, &next, 2).status, ConfigStatus::Ok);
    assert_eq!(slot_revision(&store.a), 3);
    assert_eq!(slot_revision(&store.b), 2);

    let mut invalid = manager.get().clone();
    invalid.purge_max_s = 3;
    let r = manager.apply(&mut store, &invalid, 3);
    assert_eq!(
        (r.status, r.field),
        (ConfigStatus::InvalidValue, Some("purge.max_s"))
    );
    let mut wrong_version = manager.get().clone();
    wrong_version.version = 14;
    let r = manager.apply(&mut store, &wrong_version, 3);
    assert_eq!(
        (r.status, r.field),
        (ConfigStatus::VersionMismatch, Some("version"))
    );
    assert_eq!(manager.get().revision, 3);
}

#[test]
fn storage_error_changes_nothing() {
    let mut store = MemoryConfigStore::default();
    let (mut manager, _) = ConfigManager::init(&mut store);
    store.fail_writes = true;
    let mut next = manager.get().clone();
    next.purge_max_s = 40;
    let r = manager.apply(&mut store, &next, 1);
    assert_eq!(
        (r.status, r.field),
        (ConfigStatus::StorageError, Some("nvs"))
    );
    assert_eq!(manager.get().revision, 1);
    assert_eq!(manager.get().purge_max_s, 20);
}

#[test]
fn reset_restores_defaults_with_a_new_revision() {
    let mut store = store_with("v10");
    let (mut manager, _) = ConfigManager::init(&mut store);
    assert_eq!(manager.get().revision, 4);
    assert_eq!(manager.reset(&mut store).status, ConfigStatus::Ok);
    let mut expected = Config::default();
    expected.revision = 5;
    assert_eq!(*manager.get(), expected);
}

#[test]
fn schema_constant() {
    assert_eq!(CONFIG_SCHEMA_VERSION, 15);
    let mut store = MemoryConfigStore::default();
    assert!(store.read_slot(Slot::A).is_none());
    assert_eq!(Slot::A.key(), "a");
    assert_eq!(Slot::B.key(), "b");
}
