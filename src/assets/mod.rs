//! Gerenciador de Recursos (Asset Manager) — carregador dinâmico de manifests e texturas.
//!
//! Varre recursivamente a pasta de assets para ler arquivos de manifesto JSON e carregar
//! sequências de sprites/animações correspondentes.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde_json::Value;

/// Representação de uma imagem em memória (textura/sprite RGBA).
#[derive(Clone, Debug)]
pub struct Sprite {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>, // Pixels RGBA lineares
}

impl Sprite {
    pub fn blank() -> Self {
        Self {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 0],
        }
    }
}

/// Metadados associados a uma animação carregada.
#[derive(Clone, Debug)]
pub struct AnimationMetadata {
    pub fps: f32,
    pub looping: bool,
}

/// Registro e cache central de texturas e animações carregadas via manifestos.
pub struct AssetManager {
    pub sprites: HashMap<String, Sprite>,
    pub animations: HashMap<String, Vec<Sprite>>,
    pub animation_metadata: HashMap<String, AnimationMetadata>,
}

impl AssetManager {
    pub fn new() -> Self {
        Self {
            sprites: HashMap::new(),
            animations: HashMap::new(),
            animation_metadata: HashMap::new(),
        }
    }

    /// Varre a pasta root de assets em busca de manifestos e carrega tudo.
    pub fn load_all_assets(&mut self, root_dir: &Path) -> Result<(), anyhow::Error> {
        let mut manifests = Vec::new();
        self.scan_for_manifests(root_dir, &mut manifests);
        
        log::info!("[Assets] Encontrados {} manifestos para carregar.", manifests.len());
        for manifest_path in manifests {
            if let Err(e) = self.load_manifest(&manifest_path) {
                log::warn!("[Assets] Erro ao carregar manifesto {:?}: {:?}", manifest_path, e);
            }
        }
        log::info!("[Assets] Carregamento completo: {} sprites, {} animações.", self.sprites.len(), self.animations.len());
        Ok(())
    }

    /// Busca recursivamente por arquivos JSON (ignorando globais).
    fn scan_for_manifests(&self, dir: &Path, manifests: &mut Vec<PathBuf>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    self.scan_for_manifests(&path, manifests);
                } else if path.is_file() && path.extension().map_or(false, |ext| ext == "json") {
                    let filename = path.file_name().unwrap().to_string_lossy();
                    if filename != "global_manifest.json" && filename != "manifest_ocean_package.json" {
                        manifests.push(path);
                    }
                }
            }
        }
    }

    /// Abre e interpreta um manifesto JSON.
    fn load_manifest(&mut self, manifest_path: &Path) -> Result<(), anyhow::Error> {
        let file = fs::File::open(manifest_path)?;
        let json: Value = serde_json::from_reader(file)?;
        let base_dir = manifest_path.parent().unwrap_or(Path::new(""));

        // Se for grupo de assets geral, apenas ignoramos para carregar as folhas diretamente
        if json.get("type").and_then(|v| v.as_str()) == Some("asset_group") {
            return Ok(());
        }

        // Caso 1: Manifesto de Sprite/Animação genérica
        if let Some(asset_name) = json.get("asset").and_then(|v| v.as_str()) {
            let recommended_fps = json.get("recommended_fps")
                .or_else(|| json.get("animation").and_then(|a| a.get("recommended_fps")))
                .and_then(|v| v.as_f64())
                .unwrap_or(24.0) as f32;
            let looping = json.get("loop")
                .or_else(|| json.get("animation").and_then(|a| a.get("loop")))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let mut frame_paths = Vec::new();

            // Tenta as chaves "files", "order" ou "frames"
            if let Some(files_arr) = json.get("files").and_then(|v| v.as_array()) {
                for f in files_arr {
                    if let Some(f_str) = f.as_str() {
                        frame_paths.push(base_dir.join(f_str));
                    }
                }
            } else if let Some(order_arr) = json.get("order").and_then(|v| v.as_array()) {
                for f in order_arr {
                    if let Some(f_str) = f.as_str() {
                        frame_paths.push(base_dir.join(f_str));
                    }
                }
            } else if let Some(frames_val) = json.get("frames") {
                if let Some(frames_arr) = frames_val.as_array() {
                    for f in frames_arr {
                        if let Some(f_str) = f.as_str() {
                            frame_paths.push(base_dir.join(f_str));
                        } else if let Some(f_obj) = f.as_object() {
                            if let Some(f_str) = f_obj.get("file").and_then(|v| v.as_str()) {
                                frame_paths.push(base_dir.join(f_str));
                            }
                        }
                    }
                } else if let Some(frame_count) = json.get("frame_count").or_else(|| json.get("frames")).and_then(|v| v.as_u64()) {
                    if let Some(pattern) = json.get("path_pattern").and_then(|v| v.as_str()) {
                        for idx in 1..=frame_count {
                            let f_str = pattern.replace("{frame:03}", &format!("{:03}", idx));
                            frame_paths.push(base_dir.join(f_str));
                        }
                    } else if let Some(prefix) = json.get("frames_prefix").and_then(|v| v.as_str()) {
                        for idx in 1..=frame_count {
                            let f_str = format!("{}{:03}.png", prefix, idx);
                            frame_paths.push(base_dir.join(f_str));
                        }
                    }
                }
            }

            // Carrega os arquivos
            let mut sprites = Vec::new();
            for path in frame_paths {
                if let Ok(sprite) = self.load_sprite_file(&path) {
                    sprites.push(sprite);
                }
            }

            // Se for mapa clássico de água estática ou layers
            if asset_name == "map_classic_base" {
                if let Some(base_path) = json.get("files").and_then(|f| f.get("base")).and_then(|v| v.as_str()) {
                    if let Ok(sprite) = self.load_sprite_file(&base_dir.join(base_path)) {
                        self.sprites.insert(asset_name.to_string(), sprite);
                    }
                }
            }

            if !sprites.is_empty() {
                if sprites.len() == 1 {
                    self.sprites.insert(asset_name.to_string(), sprites[0].clone());
                } else {
                    self.animations.insert(asset_name.to_string(), sprites);
                    self.animation_metadata.insert(asset_name.to_string(), AnimationMetadata {
                        fps: recommended_fps,
                        looping,
                    });
                }
            }
        }

        // Caso 2: Manifesto de Navio (Ship)
        let ship_id = json.get("asset_id")
            .or_else(|| json.get("id"))
            .and_then(|v| v.as_str());

        if let Some(name) = ship_id {
            // Carrega base horizontal
            if let Some(base_path) = json.get("base").and_then(|b| b.get("path")).and_then(|v| v.as_str()) {
                if let Ok(sprite) = self.load_sprite_file(&base_dir.join(base_path)) {
                    self.sprites.insert(format!("{}_base", name), sprite);
                }
            }
            // Carrega base vertical se houver
            if let Some(base_path_vert) = json.get("base").and_then(|b| b.get("vertical_alternative_path")).and_then(|v| v.as_str()) {
                if let Ok(sprite) = self.load_sprite_file(&base_dir.join(base_path_vert)) {
                    self.sprites.insert(format!("{}_base_vertical", name), sprite);
                }
            }
            if let Some(base_path_vert_opt) = json.get("optional_variants").and_then(|o| o.get("vertical_reference_base")).and_then(|b| b.get("path")).and_then(|v| v.as_str()) {
                if let Ok(sprite) = self.load_sprite_file(&base_dir.join(base_path_vert_opt)) {
                    self.sprites.insert(format!("{}_base_vertical", name), sprite);
                }
            }

            // Carrega Overlays de Dano
            if let Some(damage_obj) = json.get("damage_overlays").and_then(|d| d.as_object()) {
                for (key, val) in damage_obj {
                    if let Some(overlay_path) = val.as_str() {
                        if let Ok(sprite) = self.load_sprite_file(&base_dir.join(overlay_path)) {
                            self.sprites.insert(format!("{}_damage_{}", name, key), sprite);
                        }
                    }
                }
            }

            // Carrega Animações de Navio
            if let Some(anims) = json.get("animations").and_then(|a| a.as_object()) {
                // Reveal
                if let Some(reveal_val) = anims.get("reveal") {
                    if let Ok((frames, meta)) = self.parse_ship_animation(base_dir, reveal_val) {
                        self.animations.insert(format!("{}_reveal", name), frames);
                        self.animation_metadata.insert(format!("{}_reveal", name), meta);
                    }
                }
                // Sink
                if let Some(sink_val) = anims.get("sink") {
                    if let Ok((frames, meta)) = self.parse_ship_animation(base_dir, sink_val) {
                        self.animations.insert(format!("{}_sink", name), frames);
                        self.animation_metadata.insert(format!("{}_sink", name), meta);
                    }
                }
                // Hit/Hit por Célula
                if let Some(hit_val) = anims.get("hit_by_cell").or_else(|| anims.get("hit")) {
                    if let Some(hit_cells) = hit_val.as_object() {
                        for (cell_key, cell_anim) in hit_cells {
                            if let Ok((frames, meta)) = self.parse_ship_animation(base_dir, cell_anim) {
                                self.animations.insert(format!("{}_hit_{}", name, cell_key), frames);
                                self.animation_metadata.insert(format!("{}_hit_{}", name, cell_key), meta);
                            }
                        }
                    } else if let Some(hit_sections) = hit_val.get("sections").and_then(|s| s.as_object()) {
                        for (cell_key, cell_val) in hit_sections {
                            if let Some(files_arr) = cell_val.as_array() {
                                let mut frames = Vec::new();
                                for f in files_arr {
                                    if let Some(f_str) = f.as_str() {
                                        if let Ok(sprite) = self.load_sprite_file(&base_dir.join(f_str)) {
                                            frames.push(sprite);
                                        }
                                    }
                                }
                                if !frames.is_empty() {
                                    let fps = hit_val.get("fps").and_then(|v| v.as_f64()).unwrap_or(24.0) as f32;
                                    let looping = hit_val.get("loop").and_then(|v| v.as_bool()).unwrap_or(false);
                                    self.animations.insert(format!("{}_hit_{}", name, cell_key), frames);
                                    self.animation_metadata.insert(format!("{}_hit_{}", name, cell_key), AnimationMetadata { fps, looping });
                                }
                            } else if let Some(pattern) = cell_val.as_str() {
                                let mut frames = Vec::new();
                                let frame_count = hit_val.get("frames").and_then(|v| v.as_u64()).unwrap_or(12);
                                for idx in 1..=frame_count {
                                    let f_str = pattern.replace("{frame:03}", &format!("{:03}", idx));
                                    let f_path = Path::new(&f_str);
                                    if let Ok(sprite) = self.load_sprite_file(f_path) {
                                        frames.push(sprite);
                                    } else if let Ok(sprite) = self.load_sprite_file(&base_dir.join(&f_str)) {
                                        frames.push(sprite);
                                    }
                                }
                                if !frames.is_empty() {
                                    let fps = hit_val.get("fps").and_then(|v| v.as_f64()).unwrap_or(24.0) as f32;
                                    let looping = hit_val.get("loop").and_then(|v| v.as_bool()).unwrap_or(false);
                                    self.animations.insert(format!("{}_hit_{}", name, cell_key), frames);
                                    self.animation_metadata.insert(format!("{}_hit_{}", name, cell_key), AnimationMetadata { fps, looping });
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Utilitário interno para carregar frames baseados em pattern/prefixo
    fn parse_ship_animation(&self, base_dir: &Path, value: &Value) -> Result<(Vec<Sprite>, AnimationMetadata), anyhow::Error> {
        let fps = value.get("fps").and_then(|v| v.as_f64()).unwrap_or(24.0) as f32;
        let looping = value.get("loop").and_then(|v| v.as_bool()).unwrap_or(false);
        let frame_count = value.get("frame_count")
            .or_else(|| value.get("frames").filter(|v| v.is_number()))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;

        let mut frame_paths = Vec::new();

        if let Some(frames_arr) = value.get("frames").and_then(|v| v.as_array()) {
            for f in frames_arr {
                if let Some(f_str) = f.as_str() {
                    frame_paths.push(base_dir.join(f_str));
                }
            }
        } else if let Some(pattern) = value.get("path_pattern").and_then(|v| v.as_str()) {
            for idx in 1..=frame_count {
                let f_str = pattern.replace("{frame:03}", &format!("{:03}", idx));
                frame_paths.push(base_dir.join(f_str));
            }
        } else if let Some(prefix) = value.get("frames_prefix").and_then(|v| v.as_str()) {
            for idx in 1..=frame_count {
                let f_str = format!("{}{:03}.png", prefix, idx);
                frame_paths.push(base_dir.join(f_str));
            }
        }

        let mut frames = Vec::new();
        for path in frame_paths {
            if let Ok(sprite) = self.load_sprite_file(&path) {
                frames.push(sprite);
            }
        }

        if frames.is_empty() {
            Err(anyhow::anyhow!("Não foi possível carregar nenhum frame."))
        } else {
            Ok((frames, AnimationMetadata { fps, looping }))
        }
    }

    /// Abre e converte um arquivo PNG em Sprite.
    pub fn load_sprite_file(&self, path: &Path) -> Result<Sprite, anyhow::Error> {
        let img = image::open(path)?.to_rgba8();
        let (width, height) = img.dimensions();
        Ok(Sprite {
            width,
            height,
            pixels: img.into_raw(),
        })
    }

    /// Recupera um sprite estático por nome.
    pub fn get_sprite(&self, name: &str) -> Option<&Sprite> {
        self.sprites.get(name)
    }

    /// Recupera a lista de frames de uma animação.
    pub fn get_animation(&self, name: &str) -> Option<(&[Sprite], &AnimationMetadata)> {
        let frames = self.animations.get(name)?;
        let meta = self.animation_metadata.get(name)?;
        Some((frames, meta))
    }
}

impl Default for AssetManager {
    fn default() -> Self { Self::new() }
}
