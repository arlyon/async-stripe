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
