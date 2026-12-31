//! Semantic analysis: symbol collection, type checking, constant folding and overload resolution.

pub mod builtins;
pub mod checker;
pub mod const_eval;
pub mod table;
pub mod types;

use crate::diagnostic::{Code, Diagnostic};
use crate::intern::Interner;
use crate::scope::{self, Bindings};
use crate::syntax::ast::SyntaxTree;

pub use checker::{EventHandlers, StructLayout, TypeCheckInfo};
pub use table::SymbolTable;
pub use types::{BuiltinStruct, FunctionId, GlobalId, LocalId, Type, TypeDefId};

/// The checked program, ready for lowering to the interpreter (stage 3).
#[derive(Clone, Debug)]
pub struct CheckedProgram {
    pub table: SymbolTable,
    pub bindings: Bindings,
    pub info: TypeCheckInfo,
    pub tree: crate::syntax::ast::SyntaxTree,
    pub interner: Interner,
}

#[derive(Clone, Debug)]
pub struct CheckResult {
    pub program: CheckedProgram,
    pub diagnostics: Vec<Diagnostic>,
}

impl CheckResult {
    pub fn is_ok(&self) -> bool {
        !self.diagnostics.iter().any(Diagnostic::is_error)
    }

    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|d| d.is_error())
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == crate::diagnostic::Severity::Warning)
    }
}

/// Run scope resolution and type checking over a parsed syntax tree.
#[must_use]
pub fn check(tree: &SyntaxTree, interner: &Interner) -> CheckResult {
    let mut diagnostics = Vec::new();
    let mut table = SymbolTable::collect(tree, interner, &mut diagnostics);
    let mut bindings = scope::resolve(tree, interner, &table, &mut diagnostics);
    let info = checker::check_types(tree, interner, &mut table, &mut bindings, &mut diagnostics);
    let program = CheckedProgram {
        table,
        bindings,
        info,
        tree: tree.clone(),
        interner: interner.clone(),
    };
    let metadata = crate::indicator::IndicatorMetadata::extract(&program);
    let indicator_context = crate::indicator::has_indicator_context(&program);
    let mut seen_chart_window = false;
    let mut seen_separate_window = false;
    for property in &program.tree.properties {
        let name = program.interner.resolve(property.name);
        match crate::indicator::property_name_status(name) {
            crate::indicator::PropertyNameStatus::Valid => {}
            crate::indicator::PropertyNameStatus::Unknown => {
                diagnostics.push(Diagnostic::error(
                    Code::UnknownProperty,
                    property.span,
                    format!("unknown property '{name}'"),
                ));
            }
            crate::indicator::PropertyNameStatus::InvalidIndex => {
                diagnostics.push(Diagnostic::error(
                    Code::InvalidPropertyIndex,
                    property.span,
                    format!("'{name}' - invalid property index"),
                ));
            }
        }
        if name == "indicator_chart_window" {
            if seen_separate_window {
                diagnostics.push(Diagnostic::warning(
                    Code::IndicatorDuplicateProperty,
                    property.span,
                    "property already exists with different value and will be skipped",
                ));
            }
            seen_chart_window = true;
        } else if name == "indicator_separate_window" {
            if seen_chart_window {
                diagnostics.push(Diagnostic::warning(
                    Code::IndicatorDuplicateProperty,
                    property.span,
                    "property already exists with different value and will be skipped",
                ));
            }
            seen_separate_window = true;
        }
    }
    if indicator_context {
        if !seen_chart_window && !seen_separate_window {
            diagnostics.push(Diagnostic::warning(
                Code::IndicatorNoWindow,
                crate::span::Span::dummy(),
                "no indicator window property is defined, indicator_chart_window is applied",
            ));
        }
        if metadata.plots.is_empty() {
            diagnostics.push(Diagnostic::warning(
                Code::IndicatorNoPlots,
                crate::span::Span::dummy(),
                "no indicator plot defined for indicator",
            ));
        }
    }
    let required = metadata.required_buffer_count();
    if required > metadata.buffer_count {
        diagnostics.push(Diagnostic::warning(
            Code::IndicatorBuffersInsufficient,
            crate::span::Span::dummy(),
            format!(
                "indicator buffers amount is less than needed: declared {}, plots need {required}",
                metadata.buffer_count
            ),
        ));
    }
    CheckResult {
        program,
        diagnostics,
    }
}
