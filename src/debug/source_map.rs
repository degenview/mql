//! Which statements of an MQL5 program can be stopped at, where they sit in the source, and which
//! local names are in scope at each.
//!
//! The interpreter walks the syntax tree, so a stop is always "before this statement". A statement
//! is identified by the byte offset where the parser anchored it. Lines are never identities: a
//! statement can span several lines and a line can hold several statements.

use crate::check::table::FunctionKind;
use crate::check::types::{FunctionId, LocalId};
use crate::intern::Symbol;
use crate::lower::LoweredProgram;
use crate::syntax::ast::{
    Declarator, ForInit, FunctionDecl, Item, ItemKind, StmtId, StmtKind, SyntaxTree, VarDecl,
};
use crate::{FileId, SourceMap as FileSourceMap, Span};

/// A statement the interpreter runs, in source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Executable {
    /// Byte offset of the statement's start in its source file.
    pub offset: usize,
    /// One-based line and column of that offset.
    pub line: usize,
    pub column: usize,
    /// The user function whose body holds the statement.
    pub function: Option<FunctionId>,
    /// The newest local name visible when the statement starts, as an index into the scope table.
    scope: Option<u32>,
}

/// How a local name came to exist.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclarationKind {
    /// A parameter of a user function.
    Parameter,
    /// A local variable declared in a statement.
    Local,
    /// A `static` local, kept across calls.
    StaticLocal,
}

impl DeclarationKind {
    pub fn is_static(self) -> bool {
        matches!(self, Self::StaticLocal)
    }
}

/// A local name in scope. Entries form chains through `parent`: each statement points at the newest
/// name visible to it, and earlier declarations in the same or enclosing blocks follow.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeEntry {
    /// The name shown to the person.
    pub name: String,
    pub local: LocalId,
    pub kind: DeclarationKind,
    /// The statement or parameter that declares it.
    pub offset: usize,
    /// The function whose body holds this local.
    pub function: Option<FunctionId>,
    parent: Option<u32>,
}

/// Where a breakpoint on a line lands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LineResolution {
    /// The first statement that starts on the line.
    Executable { offset: usize },
    /// Nothing runs from this line.
    NotExecutable(NotExecutable),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotExecutable {
    /// A blank line, a comment, a continuation or a line past the end.
    NoCode,
    /// A function header: declaring a function runs nothing; its body does.
    FunctionHeader,
    /// An item, class, enum, global or input declaration.
    Declaration,
}

impl NotExecutable {
    pub fn describe(self) -> &'static str {
        match self {
            Self::NoCode => "There is no code to stop at on this line.",
            Self::FunctionHeader => {
                "Declaring a function runs nothing; stop inside its body instead."
            }
            Self::Declaration => "This declaration runs nothing.",
        }
    }
}

/// The stoppable statements of one program, ordered by offset, and the names in scope at each.
#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    executables: Vec<Executable>,
    scope: Vec<ScopeEntry>,
    /// Lines that declare something that never runs, to say why a breakpoint there is refused.
    declarations: Vec<(usize, NotExecutable)>,
    /// Labels for the function ids in the source map.
    function_names: Vec<String>,
}

struct Builder<'a> {
    lowered: &'a LoweredProgram,
    sources: &'a FileSourceMap,
    executables: Vec<Executable>,
    scope: Vec<ScopeEntry>,
    declarations: Vec<(usize, NotExecutable)>,
    function_names: Vec<String>,
}

impl SourceMap {
    pub fn build(lowered: &LoweredProgram, sources: &FileSourceMap) -> Self {
        let mut builder = Builder {
            lowered,
            sources,
            executables: Vec::new(),
            scope: Vec::new(),
            declarations: Vec::new(),
            function_names: Vec::new(),
        };
        let table = &lowered.program.table;
        builder.function_names = table
            .functions
            .iter()
            .map(|func| {
                let name = lowered.program.interner.resolve(func.name).to_owned();
                match func.kind {
                    FunctionKind::Constructor | FunctionKind::Destructor => format!("{name}()"),
                    FunctionKind::Operator => format!("operator{name}()"),
                    _ => format!("{name}()"),
                }
            })
            .collect();
        builder.items(&lowered.program.tree.items);
        let mut map = Self {
            executables: builder.executables,
            scope: builder.scope,
            declarations: builder.declarations,
            function_names: builder.function_names,
        };
        map.executables.sort_by_key(|executable| executable.offset);
        map.executables.dedup_by_key(|executable| executable.offset);
        map
    }

    /// The name of a function as the call stack shows it.
    pub fn function_label(&self, id: FunctionId) -> String {
        self.function_names
            .get(id as usize)
            .cloned()
            .unwrap_or_else(|| "function()".to_owned())
    }

    /// The names a statement can see when it starts, nearest declaration first, each name once.
    pub fn visible(&self, offset: usize) -> Vec<&ScopeEntry> {
        let mut seen = std::collections::HashSet::new();
        let mut visible = Vec::new();
        let mut next = self.at(offset).and_then(|executable| executable.scope);
        while let Some(index) = next {
            let Some(entry) = self.scope.get(index as usize) else {
                break;
            };
            if seen.insert(entry.name.as_str()) {
                visible.push(entry);
            }
            next = entry.parent;
        }
        visible
    }

    /// The position of the statement among the stoppable ones, for per-statement bit sets.
    pub fn index_of(&self, offset: usize) -> Option<usize> {
        self.executables
            .binary_search_by_key(&offset, |executable| executable.offset)
            .ok()
    }

    /// The stoppable statement that starts at `offset`.
    pub fn at(&self, offset: usize) -> Option<&Executable> {
        self.index_of(offset)
            .and_then(|index| self.executables.get(index))
    }

    #[cfg(test)]
    pub fn executables(&self) -> &[Executable] {
        &self.executables
    }

    /// Where a breakpoint set on `line` (one-based) goes.
    pub fn resolve_line(&self, line: usize) -> LineResolution {
        if let Some(executable) = self
            .executables
            .iter()
            .find(|executable| executable.line == line)
        {
            return LineResolution::Executable {
                offset: executable.offset,
            };
        }
        let reason = self
            .declarations
            .iter()
            .find(|(declared, _)| *declared == line)
            .map_or(NotExecutable::NoCode, |(_, reason)| *reason);
        LineResolution::NotExecutable(reason)
    }
}

impl<'a> Builder<'a> {
    fn items(&mut self, items: &[Item]) {
        for item in items {
            match &item.kind {
                ItemKind::Namespace(decl) => self.items(&decl.items),
                ItemKind::Class(class) => {
                    self.declaration(item.span, NotExecutable::Declaration);
                    self.class_members(&class.members);
                }
                ItemKind::Enum(_) | ItemKind::Typedef(_) | ItemKind::InputGroup { .. } => {
                    self.declaration(item.span, NotExecutable::Declaration);
                }
                ItemKind::Variables(var) => {
                    for decl in &var.decls {
                        self.declaration(decl.span, NotExecutable::Declaration);
                    }
                }
                ItemKind::Function(decl) => {
                    self.function(decl, item.span);
                }
                ItemKind::Error => {}
            }
        }
    }

    fn class_members(&mut self, members: &[Item]) {
        for member in members {
            match &member.kind {
                ItemKind::Function(decl) => self.function(decl, member.span),
                ItemKind::Variables(var) => {
                    for decl in &var.decls {
                        self.declaration(decl.span, NotExecutable::Declaration);
                    }
                }
                ItemKind::Class(class) => {
                    self.declaration(member.span, NotExecutable::Declaration);
                    self.class_members(&class.members);
                }
                ItemKind::Enum(_) | ItemKind::Typedef(_) | ItemKind::InputGroup { .. } => {
                    self.declaration(member.span, NotExecutable::Declaration);
                }
                ItemKind::Namespace(decl) => self.items(&decl.items),
                ItemKind::Error => {}
            }
        }
    }

    fn declaration(&mut self, span: Span, reason: NotExecutable) {
        if span.file != FileId::ROOT {
            return;
        }
        if let Some((line, _)) = self.sources.line_col(span) {
            self.declarations.push((line.max(1) as usize, reason));
        }
    }

    fn function(&mut self, decl: &FunctionDecl, item_span: Span) {
        let Some(id) = self
            .lowered
            .program
            .table
            .function_by_span
            .get(&item_span)
            .copied()
        else {
            return;
        };
        self.declaration(item_span, NotExecutable::FunctionHeader);
        let Some(func) = self.lowered.program.table.functions.get(id as usize) else {
            return;
        };
        let mut head: Option<u32> = None;
        for param in &func.params {
            let Some(name) = param.name else {
                continue;
            };
            let Some(local) = self
                .lowered
                .program
                .bindings
                .declarations
                .get(&param.span)
                .copied()
            else {
                continue;
            };
            let display = self.lowered.program.interner.resolve(name).to_owned();
            if let Some(entry) = self.push_scope(
                &display,
                local,
                DeclarationKind::Parameter,
                param.span.start as usize,
                id,
                head,
            ) {
                head = Some(entry);
            }
        }
        if let Some(body) = &func.body {
            self.block(body, head, id);
        }
        let _ = decl;
    }

    #[allow(clippy::too_many_arguments)]
    fn push_scope(
        &mut self,
        name: &str,
        local: LocalId,
        kind: DeclarationKind,
        offset: usize,
        function: FunctionId,
        parent: Option<u32>,
    ) -> Option<u32> {
        let index = u32::try_from(self.scope.len()).ok()?;
        self.scope.push(ScopeEntry {
            name: name.to_owned(),
            local,
            kind,
            offset,
            function: Some(function),
            parent,
        });
        Some(index)
    }

    fn block(&mut self, statements: &[StmtId], head: Option<u32>, function: FunctionId) {
        let mut head = head;
        for id in statements {
            self.statement(*id, &mut head, function);
        }
    }

    fn statement(&mut self, id: StmtId, head: &mut Option<u32>, function: FunctionId) {
        let Some(stmt) = self.lowered.program.tree.stmt(id).cloned() else {
            return;
        };
        let span = stmt.span;
        match &stmt.kind {
            StmtKind::Block(statements) => {
                self.block(statements, *head, function);
                return;
            }
            StmtKind::Error | StmtKind::Empty => return,
            _ => {}
        }
        if span.file == FileId::ROOT
            && let Some((line, column)) = self.sources.line_col(span)
            && !(line == 0 && column == 0)
        {
            self.executables.push(Executable {
                offset: span.start as usize,
                line: line.max(1) as usize,
                column: column.max(1) as usize,
                function: Some(function),
                scope: *head,
            });
        }
        match &stmt.kind {
            StmtKind::Decl(var) => self.declare_locals(var, head, function),
            StmtKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                let mut inner = *head;
                self.statement(*then_branch, &mut inner, function);
                if let Some(else_branch) = else_branch {
                    let mut inner = *head;
                    self.statement(*else_branch, &mut inner, function);
                }
            }
            StmtKind::While { body, .. } | StmtKind::DoWhile { body, .. } => {
                let mut inner = *head;
                self.statement(*body, &mut inner, function);
            }
            StmtKind::For { init, body, .. } => {
                let mut loop_head = *head;
                if let Some(ForInit::Decl(var)) = init {
                    self.declare_locals(var, &mut loop_head, function);
                }
                let mut inner = loop_head;
                self.statement(*body, &mut inner, function);
            }
            StmtKind::Switch { cases, .. } => {
                let mut inner = *head;
                for case in cases {
                    for child in &case.stmts {
                        self.statement(*child, &mut inner, function);
                    }
                }
            }
            StmtKind::Expr(_)
            | StmtKind::Break
            | StmtKind::Continue
            | StmtKind::Return(_)
            | StmtKind::Delete(_) => {}
            StmtKind::Block(_) | StmtKind::Error | StmtKind::Empty => {}
        }
    }

    fn declare_locals(&mut self, var: &VarDecl, head: &mut Option<u32>, function: FunctionId) {
        for decl in &var.decls {
            let Some(&local) = self.lowered.program.bindings.declarations.get(&decl.span) else {
                continue;
            };
            let info = self.lowered.program.bindings.locals.get(local as usize);
            let kind = if info.is_some_and(|info| info.is_static) || var.modifiers.is_static {
                DeclarationKind::StaticLocal
            } else {
                DeclarationKind::Local
            };
            let name = decl_name(decl, &self.lowered.program.interner);
            if let Some(entry) = self.push_scope(
                &name,
                local,
                kind,
                decl.span.start as usize,
                function,
                *head,
            ) {
                *head = Some(entry);
            }
        }
    }
}

fn decl_name(decl: &Declarator, interner: &crate::Interner) -> String {
    let symbol: Symbol = decl.name;
    interner.resolve(symbol).to_owned()
}

/// Keeps the syntax tree type used by the builder linked without documenting internals.
#[allow(dead_code)]
fn _tree_shape(tree: &SyntaxTree) -> usize {
    tree.stmts.len()
}
