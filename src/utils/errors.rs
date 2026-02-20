//! Gestion des erreurs pour syspect
//! 
//! Ce module définit les types d'erreurs personnalisés et fournit
//! des utilitaires pour la gestion d'erreurs cohérente.

use thiserror::Error;

/// Erreurs principales de l'application syspect
#[derive(Error, Debug)]
pub enum SyspectError {
    #[error("Erreur de collecte des métriques: {0}")]
    CollectionError(String),
    
    #[error("Erreur d'affichage: {0}")]
    DisplayError(String),
    
    #[error("Erreur d'export: {0}")]
    ExportError(String),
    
    #[error("Processus non trouvé: PID {0}")]
    ProcessNotFound(u32),
    
    #[error("Permission refusée: {0}")]
    PermissionDenied(String),
    
    #[error("Configuration invalide: {0}")]
    ConfigError(String),
    
    #[error("Erreur système: {0}")]
    SystemError(#[from] std::io::Error),
    
    #[error("Erreur de sérialisation: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Erreur CSV: {0}")]
    CsvError(#[from] csv::Error),
    
    #[error("Interface non trouvée: {0}")]
    InterfaceNotFound(String),
    
    #[error("Point de montage non trouvé: {0}")]
    MountPointNotFound(String),
    
    #[error("Erreur générique: {0}")]
    AnyhowError(#[from] anyhow::Error),
}

/// Type de résultat spécifique à syspect
pub type Result<T> = std::result::Result<T, SyspectError>;

/// Extension pour convertir les erreurs std::io::Error en SyspectError
pub trait IoResultExt<T> {
    fn map_permission_err(self, context: impl Into<String>) -> Result<T>;
}

impl<T> IoResultExt<T> for std::io::Result<T> {
    fn map_permission_err(self, context: impl Into<String>) -> Result<T> {
        self.map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                SyspectError::PermissionDenied(context.into())
            } else {
                SyspectError::SystemError(e)
            }
        })
    }
}

/// Macro pour vérifier les conditions et retourner une erreur personnalisée
#[macro_export]
macro_rules! ensure {
    ($cond:expr, $err:expr) => {
        if !$cond {
            return Err($err.into());
        }
    };
}

/// Macro pour vérifier l'existence d'un processus
#[macro_export]
macro_rules! ensure_process_exists {
    ($pid:expr, $system:expr) => {
        if !$system.process(sysinfo::Pid::from($pid as usize)).is_some() {
            return Err($crate::utils::errors::SyspectError::ProcessNotFound($pid));
        }
    };
}
