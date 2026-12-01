//! Resolve missing relative modules captured in the bundle asset directory.
//! Shared browser entry modules often contain the site mount code as well as
//! the imported component. Keep the requested exports and their declarations.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_parser::Parser;
use oxc_semantic::{Scoping, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, SourceType, Span};

use crate::program::{Import, Program, Script};

pub fn load_shared(root: &Path, program: &mut Program) {
    let Some(dir) = root
        .ancestors()
        .take(3)
        .map(|parent| parent.join("assets"))
        .find(|dir| dir.is_dir())
    else {
        return;
    };
    let mut dependencies = BTreeMap::<(String, String), BTreeSet<String>>::new();
    let mut known: BTreeSet<_> = program
        .scripts
        .iter()
        .map(|script| script.path.clone())
        .collect();
    for script in &program.scripts {
        add_requests(script, &known, &mut dependencies);
    }
    while let Some(((look, file), exports)) = dependencies.pop_first() {
        let path = format!("{look}/{file}");
        if !known.insert(path.clone()) {
            continue;
        }
        let Ok(source) = fs::read_to_string(dir.join(&file)) else {
            continue;
        };
        let Some((source, imports)) = slice_exports(&source, &exports) else {
            continue;
        };
        let script = Script {
            path,
            look,
            source,
            role: "asset".to_owned(),
            imports,
            default_export: false,
        };
        add_requests(&script, &known, &mut dependencies);
        program.scripts.push(script);
    }
}

fn add_requests(
    script: &Script,
    known: &BTreeSet<String>,
    dependencies: &mut BTreeMap<(String, String), BTreeSet<String>>,
) {
    for import in &script.imports {
        let Some(name) = import.source.strip_prefix("./") else {
            continue;
        };
        if name.contains('/')
            || !name.ends_with(".js")
            || known.contains(&format!("{}/{name}", script.look))
        {
            continue;
        }
        dependencies
            .entry((script.look.clone(), name.to_owned()))
            .or_default()
            .extend(import.names.iter().cloned());
    }
}

fn slice_exports(source: &str, requested: &BTreeSet<String>) -> Option<(String, Vec<Import>)> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if !parsed.errors.is_empty() {
        return None;
    }
    let semantic = SemanticBuilder::new().build(&parsed.program);
    let symbols = semantic.semantic.scoping();
    let root = symbols.root_scope_id();
    let mut units = Vec::new();
    let mut seeds = Vec::new();
    let mut exports = String::from("export {");
    let mut imports = Vec::new();

    for statement in &parsed.program.body {
        let mut used = Uses {
            symbols,
            ids: Vec::new(),
        };
        match statement {
            Statement::ExportNamedDeclaration(named) if named.source.is_none() => {
                for specifier in &named.specifiers {
                    let local = specifier.local.name();
                    let external = specifier.exported.name();
                    if requested.contains(external.as_str()) {
                        let symbol = symbols.get_binding(root, local.as_str())?;
                        seeds.push(symbols.symbol_span(symbol));
                        exports.push_str(&format!("{local} as {external},"));
                    }
                }
            }
            Statement::VariableDeclaration(declaration) => {
                for binding in &declaration.declarations {
                    used.ids.clear();
                    used.visit_variable_declarator(binding);
                    let span = binding.span;
                    let code = format!(
                        "{} {};",
                        declaration.kind.as_str(),
                        span.source_text(source)
                    );
                    units.push(Unit {
                        span,
                        code,
                        uses: used.ids.clone(),
                        import: None,
                    });
                }
            }
            Statement::FunctionDeclaration(_)
            | Statement::ClassDeclaration(_)
            | Statement::ImportDeclaration(_) => {
                used.visit_statement(statement);
                let span = statement.span();
                let import = if let Statement::ImportDeclaration(import) = statement {
                    Some(Import::read(import))
                } else {
                    None
                };
                units.push(Unit {
                    span,
                    code: span.source_text(source).to_owned(),
                    uses: used.ids,
                    import,
                });
            }
            _ => {}
        }
    }
    if seeds.len() != requested.len() || seeds.is_empty() {
        return None;
    }
    exports.push_str("};");
    let mut selected = BTreeSet::new();
    while let Some(seed) = seeds.pop() {
        let index = units.partition_point(|unit| unit.span.end <= seed.start);
        if units
            .get(index)
            .is_some_and(|unit| unit.span.start <= seed.start && unit.span.end >= seed.end)
            && selected.insert(index)
        {
            seeds.extend(
                units[index]
                    .uses
                    .iter()
                    .map(|symbol| symbols.symbol_span(*symbol)),
            );
        }
    }
    let mut output = String::new();
    for index in selected {
        let unit = &units[index];
        output.push_str(&unit.code);
        output.push('\n');
        imports.extend(unit.import.clone());
    }
    output.push_str(&exports);
    Some((output, imports))
}

struct Unit {
    span: Span,
    code: String,
    uses: Vec<SymbolId>,
    import: Option<Import>,
}

struct Uses<'a> {
    symbols: &'a Scoping,
    ids: Vec<SymbolId>,
}

impl<'a> Visit<'a> for Uses<'_> {
    fn visit_identifier_reference(&mut self, identifier: &IdentifierReference<'a>) {
        let Some(symbol) = identifier
            .reference_id
            .get()
            .and_then(|reference| self.symbols.get_reference(reference).symbol_id())
        else {
            return;
        };
        if self.symbols.symbol_scope_id(symbol) == self.symbols.root_scope_id() {
            self.ids.push(symbol);
        }
    }
}
