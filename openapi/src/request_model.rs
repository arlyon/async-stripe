use anyhow::Context as _;

use crate::item_catalog::{CatalogBuilder, ItemCatalog, LoweredType};
use crate::operations::{OperationType, RequestSpec};
use crate::rust_object::ObjectUsage;
use crate::rust_type::RustType;
use crate::types::RustIdent;

#[derive(Debug, Clone)]
pub struct RequestPathParam {
    pub name: String,
    pub typ: RustType,
}

/// Rendering-ready request semantics. All types have passed through item
/// allocation and named-reference lowering; no inference-side type is retained.
#[derive(Debug, Clone)]
pub struct RequestModel {
    pub ident: RustIdent,
    pub path_params: Vec<RequestPathParam>,
    pub params: Option<LoweredType>,
    pub method_type: OperationType,
    pub returned: LoweredType,
    pub doc_comment: Option<String>,
    pub req_path: String,
}

impl RequestModel {
    /// Visit signature types and the parameter fields named directly by the
    /// generated constructor/setters, even when their declaration is elsewhere.
    pub(crate) fn visit_type_uses(
        &self,
        items: &ItemCatalog,
        mut visit: impl FnMut(&RustType) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        for typ in self
            .path_params
            .iter()
            .map(|param| &param.typ)
            .chain(self.params.iter().map(|params| &params.typ))
            .chain(std::iter::once(&self.returned.typ))
        {
            visit(typ)?;
        }
        if let Some(params) = &self.params
            && let Some(crate::rust_object::RustObject::Struct(strukt)) =
                items.object_for_type(&params.typ)
        {
            for field in &strukt.fields {
                visit(&field.rust_type).with_context(|| {
                    format!("invalid constructor dependencies for request {}", self.ident)
                })?;
            }
        }
        Ok(())
    }

    pub(crate) fn signature_types_mut(&mut self) -> impl Iterator<Item = &mut RustType> {
        self.path_params
            .iter_mut()
            .map(|param| &mut param.typ)
            .chain(self.params.as_mut().map(|params| &mut params.typ))
            .chain(std::iter::once(&mut self.returned.typ))
    }

    pub(crate) fn lower(
        request: &RequestSpec,
        builder: &mut CatalogBuilder,
    ) -> anyhow::Result<Self> {
        let mut path_params = Vec::new();
        for param in &request.path_params {
            let LoweredType { typ, declaration } =
                builder.lower_type(&param.rust_type, ObjectUsage::request_param());
            anyhow::ensure!(
                declaration.is_none(),
                "path parameter `{}` of {} unexpectedly introduced a declaration",
                param.name,
                request.ident
            );
            path_params.push(RequestPathParam { name: param.name.clone(), typ });
        }
        let params = request
            .params
            .as_ref()
            .map(|params| builder.lower_type(params, ObjectUsage::request_param()));
        let returned = builder.lower_type(&request.returned, ObjectUsage::return_type());

        Ok(Self {
            ident: request.ident.clone(),
            path_params,
            params,
            method_type: request.method_type,
            returned,
            doc_comment: request.doc_comment.clone(),
            req_path: request.req_path.clone(),
        })
    }
}
