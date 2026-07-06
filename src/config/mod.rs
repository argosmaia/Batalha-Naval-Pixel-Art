//! Módulo de configuração.
//!
//! Carrega `configs/settings.json` (ou usa os padrões) e expõe a
//! struct `GameSettings` ao restante da aplicação.

pub mod settings;

pub use settings::GameSettings;

use std::path::Path;

/// Carrega as configurações de `configs/settings.json`, ou retorna os padrões.
pub fn load() -> GameSettings {
    let path = Path::new("configs/settings.json");
    if path.exists() {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
                log::warn!("[Config] Falha ao analisar settings.json: {}. Usando padrões.", e);
                GameSettings::default()
            }),
            Err(e) => {
                log::warn!("[Config] Não foi possível ler settings.json: {}. Usando padrões.", e);
                GameSettings::default()
            }
        }
    } else {
        log::info!("[Config] settings.json não encontrado. Usando padrões.");
        GameSettings::default()
    }
}

/// Persiste as configurações atuais em `configs/settings.json`.
pub fn save(settings: &GameSettings) -> anyhow::Result<()> {
    std::fs::create_dir_all("configs")?;
    let text = serde_json::to_string_pretty(settings)?;
    std::fs::write("configs/settings.json", text)?;
    log::info!("[Config] Configurações salvas em configs/settings.json");
    Ok(())
}
