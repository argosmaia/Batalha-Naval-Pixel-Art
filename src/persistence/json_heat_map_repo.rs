//! Repositório de mapas de calor baseado em JSON.
//!
//! Os mapas de calor são armazenados como arquivos JSON em `saves/heat_maps/<opponent_id>.json`.
//! Isso os torna fácees de inspecionar, fazer backup e resetar sem mexer no banco de dados.

use std::path::PathBuf;
use uuid::Uuid;
use crate::{
    application::ports::HeatMapRepository,
    core::error::AppError,
};

pub struct JsonHeatMapRepository {
    base_dir: PathBuf,
}

impl JsonHeatMapRepository {
    pub fn new(saves_dir: &str) -> Self {
        let base_dir = PathBuf::from(saves_dir).join("heat_maps");
        Self { base_dir }
    }

    fn path_for(&self, opponent_id: Uuid) -> PathBuf {
        self.base_dir.join(format!("{}.json", opponent_id))
    }
}

impl HeatMapRepository for JsonHeatMapRepository {
    fn load(&self, opponent_id: Uuid) -> Result<Vec<Vec<f32>>, AppError> {
        let path = self.path_for(opponent_id);
        if !path.exists() {
            // Retorna um mapa uniforme (sem informação a priori).
            let size = crate::domain::coordinate::BOARD_SIZE as usize;
            return Ok(vec![vec![1.0 / (size * size) as f32; size]; size]);
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| AppError::Io(e.to_string()))?;
        serde_json::from_str(&text)
            .map_err(|e| AppError::Serialization(e.to_string()))
    }

    fn save(&self, opponent_id: Uuid, map: &[Vec<f32>]) -> Result<(), AppError> {
        std::fs::create_dir_all(&self.base_dir)
            .map_err(|e| AppError::Io(e.to_string()))?;
        let path = self.path_for(opponent_id);
        let text = serde_json::to_string_pretty(map)
            .map_err(|e| AppError::Serialization(e.to_string()))?;
        std::fs::write(&path, text)
            .map_err(|e| AppError::Io(e.to_string()))?;
        log::debug!("[Persistência] Mapa de calor salvo para o oponente {}", opponent_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;

    #[test]
    fn save_and_load_heat_map() {
        let tmp = temp_dir().join("bn_test_heatmap");
        let repo = JsonHeatMapRepository::new(tmp.to_str().unwrap());
        let id = Uuid::new_v4();
        let map: Vec<Vec<f32>> = vec![vec![0.1, 0.2], vec![0.3, 0.4]];
        repo.save(id, &map).unwrap();
        let loaded = repo.load(id).unwrap();
        assert_eq!(loaded, map);
        // Limpeza
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn load_missing_returns_uniform_map() {
        let tmp = temp_dir().join("bn_test_heatmap_missing");
        let repo = JsonHeatMapRepository::new(tmp.to_str().unwrap());
        let id = Uuid::new_v4();
        let loaded = repo.load(id).unwrap();
        let size = crate::domain::coordinate::BOARD_SIZE as usize;
        assert_eq!(loaded.len(), size);
    }
}
