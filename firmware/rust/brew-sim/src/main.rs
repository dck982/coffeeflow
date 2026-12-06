//! `brew-sim <profil.json> [captures…]` : simule le moteur de phases sur le
//! modèle de pompe et de galette, une infusion par capture.
//! `brew-sim --legacy [captures…]` : rejoue l'ancien régulateur, pour le
//! calage du modèle contre les simulateurs Python.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use brew::{EngineParams, Kind, Profile};
use brew_sim::capture::{Capture, TimePuck, VolumePuck, gear_captures};
use brew_sim::criteria::{Check, Report};
use brew_sim::metrics::summarize;
use brew_sim::model::MPB015;
use brew_sim::reference::REFERENCES;
use brew_sim::{engine_run, legacy, output};

const USAGE: &str = "\
usage : brew-sim <profil.json> [captures…] [options]
        brew-sim --legacy [captures…] [--target g/s] [options]

Sans capture, les douze infusions à la pompe à engrenage du dossier captures.
  --out <dossier>    écrit un CSV et un SVG par infusion
  --noise <bar>      bruit de la mesure de pression (défaut 0,02 ; 0 : aucun)
  --delay <s>        retard de commande de la pompe (défaut 0,25)
  --seed <n>         germe du bruit (défaut 0)
  --pump-gain <k>    facteur sur la cylindrée de la pompe (défaut 1)
  --pump-max <%>     plafond de pompe du moteur (défaut 60)
  --legacy           ancien régulateur (PI de pression et cascade de débit)
  --target <g/s>     avec --legacy : débit en tasse visé (défaut 0 : PI seul)";

struct Args {
    profile: Option<PathBuf>,
    captures: Vec<PathBuf>,
    out: Option<PathBuf>,
    noise: f64,
    delay: f64,
    seed: u64,
    pump_gain: f64,
    pump_max: f32,
    legacy: bool,
    target: f64,
}

fn parse(args: Vec<String>) -> Result<Args, String> {
    let mut a = Args {
        profile: None,
        captures: Vec::new(),
        out: None,
        noise: 0.02,
        delay: MPB015.delay_s,
        seed: 0,
        pump_gain: 1.0,
        pump_max: EngineParams::default().pump_max_pct,
        legacy: false,
        target: 0.0,
    };
    let mut positional = Vec::new();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or(format!("{name} demande une valeur"));
        match arg.as_str() {
            "--out" => a.out = Some(value("--out")?.into()),
            "--noise" => {
                a.noise = value("--noise")?
                    .parse()
                    .map_err(|e| format!("--noise : {e}"))?
            }
            "--delay" => {
                a.delay = value("--delay")?
                    .parse()
                    .map_err(|e| format!("--delay : {e}"))?
            }
            "--seed" => {
                a.seed = value("--seed")?
                    .parse()
                    .map_err(|e| format!("--seed : {e}"))?
            }
            "--pump-gain" => {
                a.pump_gain = value("--pump-gain")?
                    .parse()
                    .map_err(|e| format!("--pump-gain : {e}"))?
            }
            "--pump-max" => {
                a.pump_max = value("--pump-max")?
                    .parse()
                    .map_err(|e| format!("--pump-max : {e}"))?
            }
            "--target" => {
                a.target = value("--target")?
                    .parse()
                    .map_err(|e| format!("--target : {e}"))?
            }
            "--legacy" => a.legacy = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            s if s.starts_with("--") => return Err(format!("option inconnue : {s}\n{USAGE}")),
            _ => positional.push(PathBuf::from(arg)),
        }
    }
    let mut positional = positional.into_iter();
    if !a.legacy {
        a.profile = Some(positional.next().ok_or(USAGE.to_string())?);
    }
    a.captures = positional.collect();
    if a.captures.is_empty() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../captures");
        a.captures = gear_captures(&dir);
        if a.captures.is_empty() {
            return Err(format!("aucune capture dans {}", dir.display()));
        }
    }
    Ok(a)
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1).collect()) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = if args.legacy {
        run_legacy(&args)
    } else {
        run_profile(&args)
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn run_legacy(args: &Args) -> Result<bool, String> {
    let pump = brew_sim::model::Pump {
        delay_s: args.delay,
        ml_per_rev: MPB015.ml_per_rev * args.pump_gain,
        ..MPB015
    };
    let opts = legacy::Options {
        noise_bar: args.noise,
        seed: args.seed,
        ..Default::default()
    };
    println!(
        "Ancien régulateur, cible {} g/s, retard {} s : Python / Rust\n",
        args.target, args.delay
    );
    println!(
        "{:14} {:>13} {:>13} {:>13} {:>13} {:>11} {:>13}",
        "capture", "pic bar", "plateau min", "plateau moy", "plateau max", "8 bar s", "arrêt s"
    );
    let mut ok = true;
    for path in &args.captures {
        let cap = Capture::load(path)?;
        let puck = TimePuck::from_capture(&cap, &pump, opts.scale_delay_s)?;
        let config = legacy::Config {
            target_pressure_bar: puck.target_pressure_bar,
            target_flow_g_s: args.target,
            ..Default::default()
        };
        let shot = legacy::simulate_shot(&puck, pump, config, &opts);
        let Some(s) = summarize(&shot.trace, 8.0, shot.stop_s) else {
            println!("{:14} plateau absent", cap.name);
            ok = false;
            continue;
        };
        let rust = [
            s.peak_bar,
            s.plateau_low_bar,
            s.plateau_mean_bar,
            s.plateau_high_bar,
            s.reach_s,
            shot.stop_s,
        ];
        let python = REFERENCES
            .iter()
            .find(|r| r.capture == cap.name && r.target_g_s == args.target)
            .map(|r| {
                [
                    r.peak_bar,
                    r.plateau_low_bar,
                    r.plateau_mean_bar,
                    r.plateau_high_bar,
                    r.reach_s,
                    r.stop_s,
                ]
            });
        let mut line = format!("{:14}", cap.name);
        let mut worst: f64 = 0.0;
        for (k, value) in rust.iter().enumerate() {
            match python {
                Some(p) => {
                    line += &format!(" {:>5.2}/{:<5.2}  ", p[k], value);
                    if k < 4 {
                        worst = worst.max((p[k] - value).abs());
                    }
                }
                None => line += &format!("    -/{value:<5.2}  "),
            }
        }
        if python.is_some() {
            line += &format!(" écart bar {worst:.3}");
            ok &= worst <= 0.05;
        }
        println!("{line}");
        if let Some(dir) = &args.out {
            let starts = [(0.0, "infusion".to_string())];
            output::write(
                dir,
                &format!("legacy_{}", cap.name),
                &shot.trace,
                &format!("{} (ancien régulateur)", cap.name),
                &starts,
            );
        }
    }
    Ok(ok)
}

fn check_text(c: Option<Check>, digits: usize, ok_text: bool) -> String {
    match c {
        Some(c) if ok_text => format!("{:.digits$} {}", c.value, if c.ok { "ok" } else { "HORS" }),
        Some(c) => format!("{:.digits$}", c.value),
        None => "n/a".to_string(),
    }
}

fn run_profile(args: &Args) -> Result<bool, String> {
    let path = args.profile.as_ref().ok_or(USAGE)?;
    let text = std::fs::read_to_string(path).map_err(|e| format!("{} : {e}", path.display()))?;
    let profile: Profile =
        serde_json::from_str(&text).map_err(|e| format!("{} : {e}", path.display()))?;
    profile
        .validate()
        .map_err(|e| format!("{} : profil invalide : {e:?}", path.display()))?;
    let pump = brew_sim::model::Pump {
        delay_s: args.delay,
        ml_per_rev: MPB015.ml_per_rev * args.pump_gain,
        ..MPB015
    };
    let opts = engine_run::Options {
        noise_bar: args.noise,
        seed: args.seed,
        params: EngineParams {
            pump_max_pct: args.pump_max,
            ..Default::default()
        },
        ..Default::default()
    };
    println!(
        "Profil « {} », moteur de phases, plafond de pompe {} %, retard {} s, cylindrée ×{}\n",
        profile.name, args.pump_max, args.delay, args.pump_gain
    );
    let stem = path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let mut rows = Vec::new();
    for path in &args.captures {
        let cap = Capture::load(path)?;
        let puck = VolumePuck::from_capture(&cap, &pump, opts.scale_delay_s)?;
        let run = engine_run::simulate(&profile, &puck, pump, &opts);
        let report = Report::new(&profile, &run);
        println!("{}", cap.name);
        for p in &report.phases {
            let kind = match p.kind {
                Kind::Filling => "filling",
                Kind::Preinfusion => "preinfusion",
                Kind::Ramp => "ramp",
                Kind::Brew => "brew",
            };
            println!(
                "  {:14} {:11} de {:5.1} s, {:5.1} s ({}), {:.2} bar à la fin",
                p.name,
                kind,
                p.start_s,
                p.duration_s,
                if p.timed_out { "délai" } else { "condition" },
                p.end_pressure_bar
            );
        }
        match report.summary {
            Some(s) => println!(
                "  pic {:.2} bar, plateau {:.2} / {:.2} / {:.2} bar (min, moyenne, max), pompe {:.0} à {:.0} % au plateau",
                report.peak_bar,
                s.plateau_low_bar,
                s.plateau_mean_bar,
                s.plateau_high_bar,
                s.command_low_pct,
                s.command_high_pct
            ),
            None => println!("  pic {:.2} bar, pas de plateau", report.peak_bar),
        }
        println!(
            "  arrêt {} : {:.1} g à l'arrêt, {:.1} g au final",
            report
                .stop_s
                .map_or("jamais".to_string(), |s| format!("à {s:.1} s")),
            report.weight_at_stop_g,
            report.final_weight_g
        );
        if let Some(dir) = &args.out {
            let starts: Vec<(f64, String)> = report
                .phases
                .iter()
                .map(|p| (p.start_s, p.name.clone()))
                .collect();
            output::write(
                dir,
                &format!("{stem}_{}", cap.name),
                &run.trace,
                &format!("{stem}, {}", cap.name),
                &starts,
            );
        }
        rows.push((cap.name, report));
    }
    println!(
        "\nCritères du niveau 2 (consigne d'infusion P : pic < P+0,55 ; plateau P−0,1 à P+0,2 ;"
    );
    println!(
        "montée à P−1 bar de +2,5 à +4 s après la pré-infusion ; remplissage ±0,3 ml/s après 1 s ;"
    );
    println!("rampe au plus 0,3 bar au-dessus de sa limite)\n");
    println!(
        "{:14} {:>13} {:>13} {:>10} {:>13} {:>13} {:>13} {:>6} {:>6}",
        "capture",
        "remplissage",
        "rampe +bar",
        "pic",
        "plateau min",
        "plateau max",
        "montée s",
        "arrêt",
        "final"
    );
    let mut all = true;
    for (name, r) in &rows {
        println!(
            "{:14} {:>13} {:>13} {:>10} {:>13} {:>13} {:>13} {:>6.1} {:>6.1}",
            name,
            check_text(r.filling_hold, 2, true),
            check_text(r.ramp_overshoot, 2, true),
            check_text(r.peak, 2, true),
            check_text(r.plateau_low, 2, true),
            check_text(r.plateau_high, 2, true),
            check_text(r.rise, 1, true),
            r.weight_at_stop_g,
            r.final_weight_g
        );
        all &= r.all_ok();
    }
    let held = rows.iter().filter(|(_, r)| r.all_ok()).count();
    println!(
        "\n{held} infusions sur {} tiennent tous les critères",
        rows.len()
    );
    Ok(all)
}
