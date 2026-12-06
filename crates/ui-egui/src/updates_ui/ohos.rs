//! OpenHarmony packages receive updates through their distributor.

use crate::DesignApp;

pub(crate) fn check(_: &mut DesignApp) -> Result<serde_json::Value, String> {
    Err("Update checks are unavailable on OpenHarmony".into())
}

pub(crate) fn tick(_: &mut DesignApp, _: &egui::Context) {}

pub(crate) fn show(_: &mut DesignApp, _: &mut egui::Ui) {}
