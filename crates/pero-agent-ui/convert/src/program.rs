//! Captured modules and entry exports. Relative imports resolve inside one look.

use serde::{Deserialize, Serialize};

use crate::facts::JsFile;
#[cfg(feature = "gpui-preview")]
use crate::structure::Stylesheet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Script {
    pub path: String,
    pub look: String,
    pub role: String,
    pub source: String,
    pub imports: Vec<Import>,
    pub default_export: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Import {
    pub source: String,
    pub names: Vec<String>,
}

impl Import {
    pub fn read(node: &oxc_ast::ast::ImportDeclaration<'_>) -> Self {
        use oxc_ast::ast::ImportDeclarationSpecifier::*;
        let names = node
            .specifiers
            .iter()
            .flatten()
            .map(|specifier| match specifier {
                ImportSpecifier(specifier) => specifier.imported.name().to_string(),
                ImportDefaultSpecifier(_) => "default".to_owned(),
                ImportNamespaceSpecifier(_) => "*".to_owned(),
            })
            .collect();
        Self {
            source: node.source.value.to_string(),
            names,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Program {
    pub scripts: Vec<Script>,
}

impl Program {
    pub fn assemble(files: &[JsFile]) -> Self {
        Self {
            scripts: files
                .iter()
                .filter(|file| file.stat.parse_errors.is_empty())
                .map(|file| file.script.clone())
                .collect(),
        }
    }

    pub fn entry(&self, look: Option<&str>) -> Option<&Script> {
        let look = look
            .or_else(|| {
                self.scripts
                    .iter()
                    .find(|file| file.look == "clean")
                    .map(|f| f.look.as_str())
            })
            .or_else(|| self.scripts.first().map(|f| f.look.as_str()))?;
        let imported: std::collections::BTreeSet<_> = self
            .scripts
            .iter()
            .filter(|file| file.look == look)
            .flat_map(|file| {
                file.imports
                    .iter()
                    .filter_map(|source| source.source.strip_prefix("./"))
            })
            .collect();
        self.scripts
            .iter()
            .filter(|file| file.look == look && file.default_export)
            .min_by_key(|file| {
                (
                    imported.contains(file.path.rsplit('/').next().unwrap_or(&file.path)),
                    file.role != "demo",
                )
            })
    }
}

#[derive(Deserialize)]
pub struct ViewInput {
    pub slug: String,
    pub program: Program,
    #[cfg(feature = "gpui-preview")]
    pub structure: ViewStructure,
}

#[cfg(feature = "gpui-preview")]
#[derive(Deserialize)]
pub struct ViewStructure {
    pub stylesheets: Vec<Stylesheet>,
}
