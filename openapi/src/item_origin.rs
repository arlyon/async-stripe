use std::fmt::Display;

use crate::operations::OperationId;
use crate::rust_type::DeclarationRoot;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum TypeRoot {
    Declaration(DeclarationRoot),
    OperationPathParam { operation: OperationId, index: usize },
    OperationParam(OperationId),
    OperationReturn(OperationId),
    Webhook(String),
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct ItemOrigin {
    pub type_root: TypeRoot,
    pub path: Vec<String>,
}

impl ItemOrigin {
    /// The declaration at the root itself.
    pub fn root(type_root: TypeRoot) -> Self {
        Self { type_root, path: Vec::new() }
    }

    /// The origin of a declaration nested in this one's `segment` field or variant.
    pub fn child(&self, segment: impl Display) -> Self {
        let mut path = self.path.clone();
        path.push(segment.to_string());
        Self { type_root: self.type_root.clone(), path }
    }
}
