//! Simulateur du moteur de phases en boucle fermée : modèle de pompe et de
//! galette calé sur les captures, capteurs de l'écran (Digmesa, balance,
//! pression) et, pour le calage, le régulateur d'avant le moteur.

pub mod capture;
pub mod criteria;
pub mod engine_run;
pub mod legacy;
pub mod metrics;
pub mod model;
pub mod output;
pub mod reference;
pub mod sensors;
