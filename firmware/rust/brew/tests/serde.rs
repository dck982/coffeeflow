#![cfg(feature = "serde")]

use brew::{Level, Profile, decode, default_profile, encode};

const FILE: &str = r#"{
  "format": 1,
  "name": "single espresso",
  "basket": "LM1 41 mm",
  "dose_g": 7.5,
  "temperature_c": 90.0,
  "stop_lead_g": 0.5,
  "phases": [
    {
      "name": "remplissage",
      "kind": "filling",
      "pump": { "control": "flow", "flow_ml_s": 4.5 },
      "duration_s": 10,
      "exits": [{ "measure": "pressure", "op": ">=", "value": 0.8 }]
    },
    {
      "name": "pré-infusion",
      "kind": "preinfusion",
      "pump": { "control": "flow", "pressure_bar": 2.75, "flow_ml_s": 2.8 },
      "duration_s": 6
    },
    {
      "name": "montée",
      "kind": "ramp",
      "pump": { "control": "flow", "pressure_bar": 9.0, "flow_ml_s": 9.0 },
      "transition": { "curve": "linear", "over": "time", "length": 2.5, "from_measured": false },
      "duration_s": 15,
      "exits": [{ "measure": "pressure", "op": ">=", "value": 8.0 }]
    },
    {
      "name": "infusion",
      "kind": "brew",
      "pump": { "control": "pressure", "pressure_bar": 9.0, "flow_ml_s": 9.0 },
      "duration_s": 60,
      "exits": [{ "measure": "weight", "op": ">=", "value": 20 }]
    }
  ]
}"#;

#[test]
fn file_equals_default_profile() {
    let p: Profile = serde_json::from_str(FILE).unwrap();
    assert_eq!(p, default_profile());
}

#[test]
fn json_roundtrip() {
    let p = default_profile();
    let text = serde_json::to_string(&p).unwrap();
    let q: Profile = serde_json::from_str(&text).unwrap();
    assert_eq!(q, p);
    let pretty = serde_json::to_string_pretty(&p).unwrap();
    assert_eq!(serde_json::from_str::<Profile>(&pretty).unwrap(), p);
}

#[test]
fn absent_fields_are_omitted() {
    let text = serde_json::to_string(&default_profile()).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let first = &v["phases"][0];
    assert!(first["pump"].get("pressure_bar").is_none());
    assert!(first.get("transition").is_none());
    assert!(v["phases"][1].get("exits").is_none());
    assert_eq!(v["phases"][3]["exits"][0]["op"], ">=");
    assert_eq!(v["phases"][2]["transition"]["curve"], "linear");
    assert_eq!(v["format"], 1);
    let mut p = default_profile();
    p.dose_g = None;
    p.basket.clear();
    let v: serde_json::Value = serde_json::to_value(&p).unwrap();
    assert!(v.get("dose_g").is_none() && v.get("basket").is_none());
}

#[test]
fn hold_is_a_string() {
    let mut p = default_profile();
    p.phases[1].pump.pressure_bar = Some(Level::Hold);
    p.phases[1].pump.flow_ml_s = Some(Level::Hold);
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["phases"][1]["pump"]["pressure_bar"], "hold");
    assert_eq!(v["phases"][1]["pump"]["flow_ml_s"], "hold");
    let q: Profile = serde_json::from_value(v).unwrap();
    assert_eq!(q, p);
    let bad = FILE.replace("2.75", "\"maintenir\"");
    assert!(serde_json::from_str::<Profile>(&bad).is_err());
}

#[test]
fn enums_use_the_file_names() {
    let text = FILE
        .replace("\"linear\"", "\"ease_in_out\"")
        .replace("\"time\"", "\"pumped\"")
        .replace("\">=\", \"value\": 8.0", "\"<=\", \"value\": 8.0");
    let p: Profile = serde_json::from_str(&text).unwrap();
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(v["phases"][2]["transition"]["curve"], "ease_in_out");
    assert_eq!(v["phases"][2]["transition"]["over"], "pumped");
    assert_eq!(v["phases"][2]["exits"][0]["op"], "<=");
}

#[test]
fn unknown_keys_and_enums_are_refused() {
    assert!(serde_json::from_str::<Profile>(&FILE.replace("\"basket\"", "\"panier\"")).is_err());
    assert!(serde_json::from_str::<Profile>(&FILE.replace("\"ramp\"", "\"rampe\"")).is_err());
    assert!(serde_json::from_str::<Profile>(&FILE.replace("\">=\"", "\"gte\"")).is_err());
}

#[test]
fn json_to_binary_to_json() {
    let p: Profile = serde_json::from_str(FILE).unwrap();
    let q = decode(&encode(&p)).unwrap();
    assert_eq!(
        serde_json::to_value(&q).unwrap(),
        serde_json::to_value(&p).unwrap()
    );
}
