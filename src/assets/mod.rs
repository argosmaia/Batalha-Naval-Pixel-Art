//! Gerenciador de Recursos (Asset Manager) — carregador baseado em cache para texturas, sons e fontes.
//!
//! Garante que cada recurso seja carregado no máximo uma vez e fornece handles tipados.
//! A lógica de carregamento concreta (usando `image` ou `rodio`) vive nos
//! módulos do renderizador e áudio; este módulo rastreia metadados e cache.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Um handle para uma textura carregada (chave u64 opaca).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u64);

/// Um handle para um som carregado (chave u64 opaca).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SoundHandle(pub u64);

/// Metadados para um recurso cacheado.
#[derive(Debug)]
struct AssetEntry {
    path: PathBuf,
    loaded: bool,
}

/// Registro central de recursos.
pub struct AssetManager {
    textures: HashMap<TextureHandle, AssetEntry>,
    sounds: HashMap<SoundHandle, AssetEntry>,
    next_id: u64,
}

impl AssetManager {
    pub fn new() -> Self {
        Self {
            textures: HashMap::new(),
            sounds: HashMap::new(),
            next_id: 1,
        }
    }

    /// Registra o caminho de uma textura e retorna seu handle.
    /// NÃO carrega a textura ainda (lazy loading).
    pub fn register_texture(&mut self, path: impl AsRef<Path>) -> TextureHandle {
        let handle = TextureHandle(self.next_id);
        self.next_id += 1;
        self.textures.insert(handle, AssetEntry {
            path: path.as_ref().to_path_buf(),
            loaded: false,
        });
        handle
    }

    /// Registra o caminho de um som e retorna seu handle.
    pub fn register_sound(&mut self, path: impl AsRef<Path>) -> SoundHandle {
        let handle = SoundHandle(self.next_id);
        self.next_id += 1;
        self.sounds.insert(handle, AssetEntry {
            path: path.as_ref().to_path_buf(),
            loaded: false,
        });
        handle
    }

    /// Marca uma textura como carregada (chamado pelo renderizador após envio para GPU).
    pub fn mark_texture_loaded(&mut self, handle: TextureHandle) {
        if let Some(entry) = self.textures.get_mut(&handle) {
            entry.loaded = true;
            log::debug!("[Assets] Textura carregada: {:?}", entry.path);
        }
    }

    /// Marca um som como carregado (chamado pelo sistema de áudio).
    pub fn mark_sound_loaded(&mut self, handle: SoundHandle) {
        if let Some(entry) = self.sounds.get_mut(&handle) {
            entry.loaded = true;
            log::debug!("[Assets] Som carregado: {:?}", entry.path);
        }
    }

    pub fn texture_path(&self, handle: TextureHandle) -> Option<&Path> {
        self.textures.get(&handle).map(|e| e.path.as_path())
    }

    pub fn sound_path(&self, handle: SoundHandle) -> Option<&Path> {
        self.sounds.get(&handle).map(|e| e.path.as_path())
    }

    /// Quantidade total de recursos registrados (não necessariamente carregados).
    pub fn registered_count(&self) -> usize {
        self.textures.len() + self.sounds.len()
    }
}

impl Default for AssetManager {
    fn default() -> Self { Self::new() }
}
