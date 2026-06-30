//! `timbre_core` — logique pure du projet Timbre (zéro I/O socket).
//! Types partagés, parsing AutoEQ, génération de la filter-chain PipeWire,
//! wrappers process PipeWire, gestion des profils et de l'état applicatif.

pub mod autoeq;
pub mod autoeq_index;
pub mod dsp;
pub mod error;
pub mod ipc;
pub mod pipewire;
pub mod profile;
pub mod state;
pub mod types;

pub use error::{CoreError, Result};
pub use ipc::socket_path;
pub use types::{
    AudioDevice, AutoEqHeadphone, BandType, CompressorSettings, DaemonMessage, EqBand, FeatureKey,
    MicSettings, PlaybackSettings, Profile, ProgressEvent, Request,
};
