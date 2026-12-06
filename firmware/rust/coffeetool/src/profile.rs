//! `profile load|export|diff` : le profil de la machine passe par
//! `GET/PUT /profile`. `import` et `check` travaillent sur des fichiers
//! (`profile_file.rs`).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use brew::profile::{
    DOSE_G, EXIT_FLOW_ML_S, EXIT_PRESSURE_BAR, EXIT_PUMPED_ML, EXIT_RATIO, EXIT_WEIGHT_G,
    FLOW_ML_S, PRESSURE_BAR, Range, STOP_LEAD_G, TEMPERATURE_C, TRANSITION_LENGTH,
};
use brew::{Exit, Level, Measure, Phase, Profile, Pump, Transition};
use clap::Subcommand;
use serde::Serialize;
use serde_json::Value;

use crate::http::{HttpStatusError, JsonClient};
use crate::profile_file;

#[derive(Subcommand, Debug, PartialEq)]
pub enum ProfileAction {
    /// Convertit un profil Gaggimate et l'écrit dans `profiles/<nom>.json`
    Import {
        /// Fichier Gaggimate (JSON)
        file: PathBuf,
        /// Nom local, 20 caractères au plus (obligatoire si `label` est plus long)
        #[arg(long)]
        name: Option<String>,
        /// Dose en grammes, remplace celle du fichier
        #[arg(long)]
        dose: Option<f64>,
        #[arg(long)]
        basket: Option<String>,
        /// Anticipation d'arrêt en grammes (par défaut selon le ratio)
        #[arg(long)]
        stop_lead: Option<f64>,
        /// Poids cible : ajoute « poids ≥ valeur » à la dernière phase si le
        /// profil n'a aucune condition au poids
        #[arg(long)]
        weight: Option<f64>,
        /// Écrase le fichier existant
        #[arg(long)]
        force: bool,
    },
    /// Valide un fichier de profil (notre format) sans rien envoyer
    Check { file: PathBuf },
    /// Valide un fichier, l'envoie à l'écran, le relit et compare
    Load { file: PathBuf },
    /// Écrit le profil de la machine dans notre format (sortie standard par défaut)
    Export {
        file: Option<PathBuf>,
        /// Écrase le fichier existant
        #[arg(long)]
        force: bool,
    },
    /// Dit si la machine porte ce fichier ; sinon, liste les champs qui
    /// diffèrent (code de sortie 1)
    Diff { file: PathBuf },
}

impl ProfileAction {
    /// Commandes qui travaillent sur des fichiers, sans l'écran.
    pub fn is_offline(&self) -> bool {
        matches!(
            self,
            ProfileAction::Import { .. } | ProfileAction::Check { .. }
        )
    }
}

/// Ce que la commande affiche, et si elle a réussi (`diff` : la machine porte
/// le fichier).
pub struct Outcome {
    pub text: String,
    pub success: bool,
}

impl Outcome {
    fn ok(text: String) -> Self {
        Self {
            text,
            success: true,
        }
    }
}

// --- Comparaison aux pas près -------------------------------------------

/// Un champ qui diffère : chemin dans le profil, valeur du fichier, valeur de
/// la machine.
#[derive(Debug, PartialEq)]
pub struct Difference {
    pub path: String,
    pub file: String,
    pub machine: String,
}

/// Entier de pas du format : deux valeurs sont égales si elles tombent sur le
/// même.
fn steps(value: f32, range: Range) -> i64 {
    ((f64::from(value) - f64::from(range.min)) / f64::from(range.step)).round() as i64
}

fn same(a: f32, b: f32, range: Range) -> bool {
    steps(a, range) == steps(b, range)
}

fn number(value: f32) -> String {
    format!("{value}")
}

fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => text,
        Ok(other) => other.to_string(),
        Err(_) => "?".to_string(),
    }
}

#[derive(Default)]
struct Diff(Vec<Difference>);

impl Diff {
    fn push(&mut self, path: &str, file: String, machine: String) {
        self.0.push(Difference {
            path: path.to_string(),
            file,
            machine,
        });
    }

    fn value<T: PartialEq + Serialize>(&mut self, path: &str, file: &T, machine: &T) {
        if file != machine {
            self.push(path, word(file), word(machine));
        }
    }

    fn text(&mut self, path: &str, file: &str, machine: &str) {
        if file != machine {
            self.push(path, format!("{file:?}"), format!("{machine:?}"));
        }
    }

    fn number(&mut self, path: &str, file: f32, machine: f32, range: Range) {
        if !same(file, machine, range) {
            self.push(path, number(file), number(machine));
        }
    }

    fn optional(&mut self, path: &str, file: Option<f32>, machine: Option<f32>, range: Range) {
        match (file, machine) {
            (Some(f), Some(m)) => self.number(path, f, m, range),
            (None, None) => {}
            _ => self.push(path, optional_text(file), optional_text(machine)),
        }
    }

    fn level(&mut self, path: &str, file: Option<Level>, machine: Option<Level>, range: Range) {
        match (file, machine) {
            (Some(Level::Value(f)), Some(Level::Value(m))) => self.number(path, f, m, range),
            (None, None) => {}
            _ if file == machine => {}
            _ => self.push(path, level_text(file), level_text(machine)),
        }
    }
}

fn optional_text(value: Option<f32>) -> String {
    value.map_or_else(|| "absent".to_string(), number)
}

fn level_text(level: Option<Level>) -> String {
    match level {
        None => "absent".to_string(),
        Some(Level::Hold) => "hold".to_string(),
        Some(Level::Value(v)) => number(v),
    }
}

fn pump_diff(diff: &mut Diff, at: &str, file: &Pump, machine: &Pump) {
    diff.value(
        &format!("{at}.pump.control"),
        &file.control,
        &machine.control,
    );
    diff.level(
        &format!("{at}.pump.pressure_bar"),
        file.pressure_bar,
        machine.pressure_bar,
        PRESSURE_BAR,
    );
    diff.level(
        &format!("{at}.pump.flow_ml_s"),
        file.flow_ml_s,
        machine.flow_ml_s,
        FLOW_ML_S,
    );
}

fn transition_text(t: &Transition) -> String {
    format!(
        "{} sur {} {}{}",
        word(&t.curve),
        word(&t.over),
        number(t.length),
        if t.from_measured {
            ", depuis la mesure"
        } else {
            ""
        }
    )
}

fn transition_diff(
    diff: &mut Diff,
    at: &str,
    file: &Option<Transition>,
    machine: &Option<Transition>,
) {
    match (file, machine) {
        (None, None) => {}
        (Some(f), Some(m)) => {
            let at = format!("{at}.transition");
            diff.value(&format!("{at}.curve"), &f.curve, &m.curve);
            diff.value(&format!("{at}.over"), &f.over, &m.over);
            diff.number(
                &format!("{at}.length"),
                f.length,
                m.length,
                TRANSITION_LENGTH,
            );
            diff.value(
                &format!("{at}.from_measured"),
                &f.from_measured,
                &m.from_measured,
            );
        }
        _ => {
            let text = |t: &Option<Transition>| {
                t.as_ref()
                    .map_or_else(|| "absente".to_string(), transition_text)
            };
            diff.push(&format!("{at}.transition"), text(file), text(machine));
        }
    }
}

fn exit_range(measure: Measure) -> Range {
    match measure {
        Measure::Weight => EXIT_WEIGHT_G,
        Measure::Ratio => EXIT_RATIO,
        Measure::Pressure => EXIT_PRESSURE_BAR,
        Measure::Flow => EXIT_FLOW_ML_S,
        Measure::Pumped => EXIT_PUMPED_ML,
    }
}

fn exit_diff(diff: &mut Diff, at: &str, file: &Exit, machine: &Exit) {
    diff.value(&format!("{at}.measure"), &file.measure, &machine.measure);
    diff.value(&format!("{at}.op"), &file.op, &machine.op);
    diff.number(
        &format!("{at}.value"),
        file.value,
        machine.value,
        exit_range(file.measure),
    );
}

fn phase_diff(diff: &mut Diff, at: &str, file: &Phase, machine: &Phase) {
    diff.text(&format!("{at}.name"), &file.name, &machine.name);
    diff.value(&format!("{at}.kind"), &file.kind, &machine.kind);
    pump_diff(diff, at, &file.pump, &machine.pump);
    transition_diff(diff, at, &file.transition, &machine.transition);
    diff.number(
        &format!("{at}.duration_s"),
        file.duration_s,
        machine.duration_s,
        brew::profile::DURATION_S,
    );
    if file.exits.len() != machine.exits.len() {
        diff.push(
            &format!("{at}.exits"),
            format!("{} conditions", file.exits.len()),
            format!("{} conditions", machine.exits.len()),
        );
    }
    for (i, (f, m)) in file.exits.iter().zip(&machine.exits).enumerate() {
        exit_diff(diff, &format!("{at}.exits[{i}]"), f, m);
    }
}

/// Champs qui diffèrent entre le fichier et la machine, aux pas près. Les
/// phases en trop d'un côté ne sont comptées que dans `phases`.
pub fn differences(file: &Profile, machine: &Profile) -> Vec<Difference> {
    let mut diff = Diff::default();
    diff.value("format", &file.format, &machine.format);
    diff.text("name", &file.name, &machine.name);
    diff.text("basket", &file.basket, &machine.basket);
    diff.optional("dose_g", file.dose_g, machine.dose_g, DOSE_G);
    diff.number(
        "temperature_c",
        file.temperature_c,
        machine.temperature_c,
        TEMPERATURE_C,
    );
    diff.number(
        "stop_lead_g",
        file.stop_lead_g,
        machine.stop_lead_g,
        STOP_LEAD_G,
    );
    if file.phases.len() != machine.phases.len() {
        diff.push(
            "phases",
            format!("{} phases", file.phases.len()),
            format!("{} phases", machine.phases.len()),
        );
    }
    for (i, (f, m)) in file.phases.iter().zip(&machine.phases).enumerate() {
        phase_diff(&mut diff, &format!("phases[{i}]"), f, m);
    }
    diff.0
}

fn render_differences(list: &[Difference]) -> String {
    let mut out = String::new();
    for d in list {
        out.push_str(&format!(
            "  {} : fichier {}, machine {}\n",
            d.path, d.file, d.machine
        ));
    }
    out
}

// --- Commandes ----------------------------------------------------------

fn read_file_profile(file: &Path) -> Result<Profile> {
    let text =
        std::fs::read_to_string(file).with_context(|| format!("lecture de {}", file.display()))?;
    let profile: Profile = serde_json::from_str(&text)
        .with_context(|| format!("{} : format illisible", file.display()))?;
    profile
        .validate()
        .map_err(|e| anyhow!("{} : {e}", file.display()))?;
    Ok(profile)
}

/// Le profil en JSON compact, nombres écrits au plus court (`0.1`, pas
/// `0.10000000149`).
fn wire(profile: &Profile) -> Result<Value> {
    Ok(serde_json::from_str(&serde_json::to_string(profile)?)?)
}

fn machine_profile(client: &mut dyn JsonClient) -> Result<Profile> {
    let value = client.call("GET", "/profile", None)?;
    serde_json::from_value(value).context("GET /profile : profil illisible")
}

/// Explique un refus de l'écran : le champ fautif, ou l'état qui bloque.
fn explain_rejection(error: anyhow::Error) -> anyhow::Error {
    let Some(status) = error.downcast_ref::<HttpStatusError>() else {
        return error;
    };
    let body: Value = serde_json::from_str(&status.body).unwrap_or(Value::Null);
    let text = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or("");
    match (status.status, text("error")) {
        (400, "invalid_value") => anyhow!(
            "profil refusé par l'écran : {} : {}",
            text("field"),
            text("detail")
        ),
        (400, "invalid_json") => anyhow!("profil refusé par l'écran : JSON invalide"),
        (409, reason) => {
            anyhow!("profil refusé par l'écran : cycle en cours ({reason}) ; réessayer à l'arrêt")
        }
        (500, "storage") => anyhow!("l'écran n'a pas pu enregistrer le profil (stockage)"),
        _ => error,
    }
}

fn load(file: &Path, client: &mut dyn JsonClient) -> Result<Outcome> {
    let profile = read_file_profile(file)?;
    client
        .call("PUT", "/profile", Some(&wire(&profile)?))
        .map_err(explain_rejection)?;
    let stored = machine_profile(client).context("relecture après envoi")?;
    let list = differences(&profile, &stored);
    if !list.is_empty() {
        bail!(
            "l'écran a stocké un profil différent du fichier :\n{}",
            render_differences(&list).trim_end()
        );
    }
    Ok(Outcome::ok(format!(
        "profil chargé et relu, identique aux pas près\n{}",
        profile_file::summary(&profile)
    )))
}

fn export(file: Option<&Path>, force: bool, client: &mut dyn JsonClient) -> Result<Outcome> {
    let profile = machine_profile(client)?;
    let Some(path) = file else {
        return Ok(Outcome::ok(profile_file::render(&profile)?));
    };
    profile_file::write_profile(path, &profile, force)?;
    Ok(Outcome::ok(format!(
        "écrit : {}\n{}",
        path.display(),
        profile_file::summary(&profile)
    )))
}

fn diff(file: &Path, client: &mut dyn JsonClient) -> Result<Outcome> {
    let profile = read_file_profile(file)?;
    let list = differences(&profile, &machine_profile(client)?);
    if list.is_empty() {
        return Ok(Outcome::ok(
            "la machine porte ce fichier (égalité aux pas près)\n".to_string(),
        ));
    }
    Ok(Outcome {
        text: format!(
            "la machine diffère du fichier ({} champs) :\n{}",
            list.len(),
            render_differences(&list)
        ),
        success: false,
    })
}

/// Exécute une commande qui passe par l'écran.
pub fn run(action: &ProfileAction, client: &mut dyn JsonClient) -> Result<Outcome> {
    match action {
        ProfileAction::Load { file } => load(file, client),
        ProfileAction::Export { file, force } => export(file.as_deref(), *force, client),
        ProfileAction::Diff { file } => diff(file, client),
        ProfileAction::Import { .. } | ProfileAction::Check { .. } => {
            bail!("commande hors ligne : pas de client")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::fake::FakeClient;
    use brew::{Control, default_profile};
    use serde_json::json;

    fn single() -> Profile {
        default_profile()
    }

    fn write(dir: &Path, name: &str, profile: &Profile) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, profile_file::render(profile).unwrap()).unwrap();
        path
    }

    /// Écran simulé : garde le profil reçu par PUT, le rend en GET.
    fn screen(initial: Profile) -> FakeClient {
        let mut stored = wire(&initial).unwrap();
        FakeClient::new(move |method, path, body| {
            assert_eq!(path, "/profile");
            if method == "PUT" {
                stored = body.unwrap().clone();
            }
            Ok(stored.clone())
        })
    }

    #[test]
    fn steps_decide_equality() {
        assert!(same(9.0, 9.004, PRESSURE_BAR));
        assert!(!same(9.0, 9.01, PRESSURE_BAR));
        // Le pas part du minimum : 50 + 0,5 n.
        assert!(same(90.0, 90.2, TEMPERATURE_C));
        assert!(!same(90.0, 90.3, TEMPERATURE_C));
        assert!(same(0.1, 0.100_000_01, DOSE_G));
    }

    #[test]
    fn identical_and_rounded_profiles_do_not_differ() {
        let file = single();
        let mut machine = single();
        assert!(differences(&file, &machine).is_empty());
        machine.dose_g = file.dose_g.map(|d| d + 0.03);
        machine.phases[2].pump.pressure_bar = Some(Level::Value(9.004));
        machine.phases[0].exits[0].value += 0.003;
        assert!(differences(&file, &machine).is_empty());
    }

    #[test]
    fn differences_name_the_path_and_both_values() {
        let file = single();
        let mut machine = single();
        machine.stop_lead_g = 1.0;
        machine.name = "autre".into();
        machine.phases[0].exits[0].value = 1.2;
        machine.phases[2].pump.pressure_bar = Some(Level::Hold);
        machine.phases[2].transition = None;
        machine.phases[3].pump.control = Control::Flow;
        machine.dose_g = None;
        let list = differences(&file, &machine);
        let at = |path: &str| list.iter().find(|d| d.path == path).unwrap();
        assert_eq!(at("stop_lead_g").file, "0.5");
        assert_eq!(at("stop_lead_g").machine, "1");
        assert_eq!(at("name").machine, "\"autre\"");
        assert_eq!(at("phases[0].exits[0].value").file, "0.8");
        assert_eq!(at("phases[0].exits[0].value").machine, "1.2");
        assert_eq!(at("phases[2].pump.pressure_bar").machine, "hold");
        assert_eq!(at("phases[2].transition").machine, "absente");
        assert_eq!(at("phases[3].pump.control").file, "pressure");
        assert_eq!(at("phases[3].pump.control").machine, "flow");
        assert_eq!(at("dose_g").machine, "absent");
        assert_eq!(list.len(), 7, "{list:?}");
    }

    #[test]
    fn phase_and_exit_counts_are_reported() {
        let file = single();
        let mut machine = single();
        machine.phases.pop();
        machine.phases[0].exits.clear();
        let list = differences(&file, &machine);
        let paths: Vec<_> = list.iter().map(|d| d.path.as_str()).collect();
        assert_eq!(paths, ["phases", "phases[0].exits"]);
        assert_eq!(list[0].file, format!("{} phases", file.phases.len()));
    }

    #[test]
    fn load_puts_compact_json_then_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "p.json", &single());
        let mut client = screen(default_profile());
        let out = load(&path, &mut client).unwrap();
        assert!(out.success);
        assert!(out.text.contains("identique aux pas près"), "{}", out.text);
        let methods: Vec<_> = client.calls.iter().map(|c| c.0.as_str()).collect();
        assert_eq!(methods, ["PUT", "GET"]);
        let sent = client.calls[0].2.clone().unwrap();
        assert_eq!(sent["phases"][0]["exits"][0]["value"], json!(0.8));
        assert_eq!(sent["temperature_c"], json!(90.0));
    }

    #[test]
    fn load_reports_a_screen_that_stored_something_else() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "p.json", &single());
        let mut client = FakeClient::new(|method, _, body| {
            let mut stored = body.cloned().unwrap_or_else(|| wire(&single()).unwrap());
            if method == "GET" {
                stored["temperature_c"] = json!(85.0);
            }
            Ok(stored)
        });
        let error = load(&path, &mut client).err().unwrap().to_string();
        assert!(
            error.contains("temperature_c : fichier 90, machine 85"),
            "{error}"
        );
    }

    #[test]
    fn load_validates_before_sending() {
        let dir = tempfile::tempdir().unwrap();
        let mut bad = single();
        bad.phases[0].exits[0].value = 11.0;
        let path = write(dir.path(), "bad.json", &bad);
        let mut client = screen(single());
        assert!(load(&path, &mut client).is_err());
        assert!(client.calls.is_empty());
    }

    #[test]
    fn load_shows_the_field_the_screen_refuses() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "p.json", &single());
        let mut client = FakeClient::new(|_, _, _| {
            Err(HttpStatusError {
                method: "PUT".into(),
                path: "/profile".into(),
                status: 400,
                body: r#"{"error":"invalid_value","field":"phases[0].exits[0].value","detail":"phase 1, condition 1, value : hors des bornes"}"#.into(),
            }
            .into())
        });
        let error = load(&path, &mut client).err().unwrap().to_string();
        assert!(error.contains("phases[0].exits[0].value"), "{error}");
        assert!(error.contains("hors des bornes"), "{error}");
        assert_eq!(client.calls.len(), 1);
    }

    #[test]
    fn load_explains_a_busy_screen() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "p.json", &single());
        let mut client = FakeClient::new(|_, _, _| {
            Err(HttpStatusError {
                method: "PUT".into(),
                path: "/profile".into(),
                status: 409,
                body: r#"{"error":"busy"}"#.into(),
            }
            .into())
        });
        let error = load(&path, &mut client).err().unwrap().to_string();
        assert!(error.contains("cycle en cours"), "{error}");
    }

    #[test]
    fn export_writes_what_import_writes() {
        let mut client = screen(single());
        let text = export(None, false, &mut client).unwrap().text;
        assert_eq!(text, profile_file::render(&single()).unwrap());

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.json");
        export(Some(&path), false, &mut client).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        let error = export(Some(&path), false, &mut client)
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("--force"), "{error}");
        assert!(export(Some(&path), true, &mut client).is_ok());
    }

    #[test]
    fn diff_fails_when_the_machine_differs() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "p.json", &single());
        let out = diff(&path, &mut screen(single())).unwrap();
        assert!(out.success);
        assert!(out.text.contains("porte ce fichier"));

        let mut other = single();
        other.stop_lead_g = 2.0;
        let out = diff(&path, &mut screen(other)).unwrap();
        assert!(!out.success);
        assert!(
            out.text
                .contains("  stop_lead_g : fichier 0.5, machine 2\n"),
            "{}",
            out.text
        );
    }
}
