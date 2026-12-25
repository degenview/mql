//! The regions of an MQL5 program that a profile measures.

use crate::lower::LoweredProgram;
use crate::syntax::ast::{Item, ItemKind, StmtId, StmtKind};
use crate::{FileId, SourceMap};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionKind {
    Statement,
    Loop,
    Branch,
    Function,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub kind: RegionKind,
    /// Byte offset of the first token.
    pub offset: usize,
    pub start: Position,
    pub end: Position,
    pub parent: Option<u32>,
    /// For each nested block the region of its first statement.
    pub blocks: Vec<Option<u32>>,
    pub name: Option<String>,
    pub has_children: bool,
}

impl Region {
    pub fn spans_lines(&self) -> bool {
        self.end.line > self.start.line
    }

    pub fn is_block(&self) -> bool {
        self.has_children || (self.kind != RegionKind::Statement && self.spans_lines())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionTable {
    regions: Vec<Region>,
    by_offset: Vec<(usize, u32)>,
}

impl RegionTable {
    pub fn build(lowered: &LoweredProgram, sources: &SourceMap) -> Self {
        let mut builder = Builder {
            lowered,
            sources,
            regions: Vec::new(),
        };
        builder.items(&lowered.program.tree.items);
        let regions = builder.regions;
        let mut by_offset: Vec<(usize, u32)> = regions
            .iter()
            .enumerate()
            .map(|(index, region)| (region.offset, index as u32))
            .collect();
        by_offset.sort_unstable();
        by_offset.dedup_by_key(|(offset, _)| *offset);
        Self { regions, by_offset }
    }

    pub fn len(&self) -> usize {
        self.regions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    pub fn get(&self, index: u32) -> Option<&Region> {
        self.regions.get(index as usize)
    }

    /// The region that starts at `offset`.
    #[inline]
    pub fn at_offset(&self, offset: usize) -> Option<u32> {
        self.by_offset
            .binary_search_by_key(&offset, |(start, _)| *start)
            .ok()
            .and_then(|position| self.by_offset.get(position))
            .map(|(_, index)| *index)
    }

    /// The function region declared at `offset`.
    #[inline]
    pub fn function_at(&self, offset: usize) -> Option<u32> {
        self.at_offset(offset).filter(|index| {
            self.regions
                .get(*index as usize)
                .is_some_and(|region| region.kind == RegionKind::Function)
        })
    }

    /// The innermost region whose text contains `offset`.
    pub fn enclosing(&self, offset: usize) -> Option<u32> {
        let before = self
            .by_offset
            .partition_point(|(start, _)| *start <= offset);
        self.by_offset
            .get(..before)?
            .iter()
            .rev()
            .map(|(_, index)| *index)
            .find(|index| {
                self.regions
                    .get(*index as usize)
                    .is_some_and(|region| region.end.offset >= offset)
            })
    }
}

struct Builder<'a> {
    lowered: &'a LoweredProgram,
    sources: &'a SourceMap,
    regions: Vec<Region>,
}

impl Builder<'_> {
    fn items(&mut self, items: &[Item]) {
        for item in items {
            match &item.kind {
                ItemKind::Namespace(decl) => self.items(&decl.items),
                ItemKind::Class(class) => self.items(&class.members),
                ItemKind::Function(_) => {
                    if item.span.file != FileId::ROOT {
                        continue;
                    }
                    let Some(id) = self
                        .lowered
                        .program
                        .table
                        .function_by_span
                        .get(&item.span)
                        .copied()
                    else {
                        continue;
                    };
                    let Some(func) = self.lowered.program.table.functions.get(id as usize) else {
                        continue;
                    };
                    let Some(start) = self.position(item.span.start, item.span) else {
                        continue;
                    };
                    let end = self.position(item.span.end, item.span).unwrap_or(start);
                    let index = self.regions.len() as u32;
                    let name = self.lowered.program.interner.resolve(func.name).to_owned();
                    self.regions.push(Region {
                        kind: RegionKind::Function,
                        offset: item.span.start as usize,
                        start,
                        end,
                        parent: None,
                        blocks: Vec::new(),
                        name: Some(name),
                        has_children: false,
                    });
                    if let Some(body) = &func.body {
                        self.block(body, index);
                    }
                }
                _ => {}
            }
        }
    }

    fn position(&self, offset: u32, span: crate::Span) -> Option<Position> {
        let (line, column) = self.sources.file(span.file)?.line_col(offset);
        Some(Position {
            line: line.max(1) as usize,
            column: column.max(1) as usize,
            offset: offset as usize,
        })
    }

    fn block(&mut self, statements: &[StmtId], parent: u32) -> Option<u32> {
        let first = self.regions.len();
        for id in statements {
            self.statement(*id, parent);
        }
        (self.regions.len() > first).then_some(first as u32)
    }

    fn statement(&mut self, id: StmtId, parent: u32) -> Option<u32> {
        let stmt = self.lowered.program.tree.stmt(id).cloned()?;
        let span = stmt.span;
        if span.file != FileId::ROOT {
            return None;
        }
        if matches!(stmt.kind, StmtKind::Block(_)) {
            if let StmtKind::Block(children) = &stmt.kind {
                return self.block(children, parent);
            }
            return None;
        }
        if matches!(stmt.kind, StmtKind::Error | StmtKind::Empty) {
            return None;
        }
        let start = self.position(span.start, span)?;
        let end = self.position(span.end, span).unwrap_or(start);
        let kind = match stmt.kind {
            StmtKind::For { .. } | StmtKind::While { .. } | StmtKind::DoWhile { .. } => {
                RegionKind::Loop
            }
            StmtKind::If { .. } | StmtKind::Switch { .. } => RegionKind::Branch,
            _ => RegionKind::Statement,
        };
        let index = self.regions.len() as u32;
        if let Some(parent) = self.regions.get_mut(parent as usize) {
            parent.has_children = true;
        }
        self.regions.push(Region {
            kind,
            offset: span.start as usize,
            start,
            end,
            parent: Some(parent),
            blocks: Vec::new(),
            name: None,
            has_children: false,
        });
        match &stmt.kind {
            StmtKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                let then_first = self.statement(*then_branch, index);
                let else_first = else_branch
                    .as_ref()
                    .and_then(|branch| self.statement(*branch, index));
                if let Some(region) = self.regions.get_mut(index as usize) {
                    region.blocks.push(then_first);
                    if else_branch.is_some() {
                        region.blocks.push(else_first);
                    }
                }
            }
            StmtKind::For { body, .. }
            | StmtKind::While { body, .. }
            | StmtKind::DoWhile { body, .. } => {
                let first = self.statement(*body, index);
                if let Some(region) = self.regions.get_mut(index as usize) {
                    region.blocks.push(first);
                }
            }
            StmtKind::Switch { cases, .. } => {
                for case in cases {
                    let first = self.block(&case.stmts, index);
                    if let Some(region) = self.regions.get_mut(index as usize) {
                        region.blocks.push(first);
                    }
                }
            }
            _ => {}
        }
        Some(index)
    }
}
