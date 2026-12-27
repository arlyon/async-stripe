use anyhow::ensure;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::component_catalog::ComponentId;
use crate::rust_object::{ObjectUsage, RustObject, StructField};
use crate::rust_type::RustType;
use crate::types::{RustIdent, index_id};
use crate::visitor::{Visit, VisitMut};

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct StripeOperation {
    pub method_name: String,
    pub method_type: MethodType,
    pub method_on: String,
    #[serde(rename = "operation")]
    pub operation_type: OperationType,
    pub path: String,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MethodType {
    Retrieve,
    List,
    Create,
    Update,
    Delete,
    Custom,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum OperationType {
    Get,
    Post,
    Delete,
}

index_id! {
    /// Stable identity for one operation declaration within a codegen run.
    OperationId
}

#[derive(Debug, Clone)]
pub struct RequestSpec {
    pub operation_id: OperationId,
    pub ident: RustIdent,
    pub path_params: Vec<PathParam>,
    pub params: Option<RustType>,
    pub method_type: OperationType,
    pub returned: RustType,
    pub doc_comment: Option<String>,
    pub req_path: String,
}

impl RequestSpec {
    pub fn visit<'a, V: Visit<'a>>(&'a self, visitor: &mut V) {
        visitor.visit_typ(&self.returned, ObjectUsage::return_type());
        if let Some(params) = &self.params {
            visitor.visit_typ(params, ObjectUsage::request_param());
        }
    }

    pub fn visit_mut<V: VisitMut>(&mut self, visitor: &mut V) {
        visitor.visit_typ_mut(&mut self.returned, ObjectUsage::return_type());
        if let Some(params) = &mut self.params {
            visitor.visit_typ_mut(params, ObjectUsage::request_param());
        }
    }

    pub fn param_struct_fields(&self) -> Option<&[StructField]> {
        let params = self.params.as_ref()?;
        match &params.as_rust_object()? {
            RustObject::Struct(struct_) => Some(&struct_.fields),
            _ => None,
        }
    }

    pub fn get_param_field_mut(&mut self, field: &str) -> Option<&mut RustType> {
        self.params.as_mut()?.as_object_mut()?.0.get_struct_field_mut(field)
    }

    pub fn get_param_field(&self, field: &str) -> Option<&RustType> {
        self.params.as_ref()?.as_rust_object()?.get_struct_field(field)
    }
}

#[derive(Debug, Clone)]
pub struct PathParam {
    pub name: String,
    pub rust_type: RustType,
}

/// A human-authored operation lookup key used by configuration.
///
/// Selectors are intentionally not identities: multiple components may
/// declare operations for the same method and path.
#[derive(Debug, Copy, Clone)]
pub struct OperationSelector {
    pub path: &'static str,
    pub method: OperationType,
}

#[derive(Debug, Clone)]
pub struct OperationRecord {
    pub component: ComponentId,
    pub path: String,
    pub method: OperationType,
}

/// Every operation the spec declares, and the requests generated from them.
///
/// A component's operations and requests are added together, so a cataloged
/// component always has its requests.
#[derive(Debug, Clone, Default)]
pub struct OperationCatalog {
    records: Vec<OperationRecord>,
    requests: IndexMap<ComponentId, Vec<RequestSpec>>,
}

impl OperationCatalog {
    /// Allocates an identity for each of the component's declared operations,
    /// in declaration order, and stores the requests `parse_requests` builds
    /// from those identities. An operation may be skipped, so there can be
    /// fewer requests than operations.
    pub fn add_component(
        &mut self,
        component: ComponentId,
        operations: &[StripeOperation],
        parse_requests: impl FnOnce(&[OperationId]) -> anyhow::Result<Vec<RequestSpec>>,
    ) -> anyhow::Result<()> {
        ensure!(
            !self.requests.contains_key(&component),
            "component operations were cataloged twice: {component:?}"
        );
        let first = self.records.len();
        self.records.extend(operations.iter().map(|operation| OperationRecord {
            component,
            path: normalize_path(&operation.path).to_string(),
            method: operation.operation_type,
        }));
        let ids = (first..self.records.len()).map(OperationId::from_index).collect::<Vec<_>>();
        let requests = parse_requests(&ids)?;
        debug_assert!(requests.iter().all(|request| ids.contains(&request.operation_id)));
        self.requests.insert(component, requests);
        Ok(())
    }

    #[track_caller]
    pub fn record(&self, id: OperationId) -> &OperationRecord {
        &self.records[id.index()]
    }

    pub fn request(&self, operation: OperationId) -> Option<&RequestSpec> {
        let owner = self.record(operation).component;
        self.requests_for_component(owner).iter().find(|request| request.operation_id == operation)
    }

    pub fn request_mut(&mut self, operation: OperationId) -> Option<&mut RequestSpec> {
        let owner = self.record(operation).component;
        self.requests_for_component_mut(owner)
            .iter_mut()
            .find(|request| request.operation_id == operation)
    }

    #[track_caller]
    pub fn requests_for_component(&self, component: ComponentId) -> &[RequestSpec] {
        &self.requests[&component]
    }

    #[track_caller]
    pub fn requests_for_component_mut(&mut self, component: ComponentId) -> &mut [RequestSpec] {
        &mut self.requests[&component]
    }

    #[cfg(test)]
    pub fn request_count(&self) -> usize {
        self.requests.values().map(Vec::len).sum()
    }

    /// Every declared operation with this method and path, in declaration
    /// order. More than one component may declare the same endpoint.
    pub fn candidates(&self, selector: OperationSelector) -> Vec<OperationId> {
        self.records
            .iter()
            .enumerate()
            .filter(|(_, record)| record.method == selector.method && record.path == selector.path)
            .map(|(index, _)| OperationId::from_index(index))
            .collect()
    }
}

fn normalize_path(path: &str) -> &str {
    path.strip_prefix("/v1").unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::{
        MethodType, OperationCatalog, OperationSelector, OperationType, RequestSpec,
        StripeOperation,
    };
    use crate::component_catalog::{ComponentCatalog, ComponentId};
    use crate::rust_type::RustType;
    use crate::types::{ComponentName, RustIdent};

    fn operation(path: &str) -> StripeOperation {
        StripeOperation {
            method_name: "retrieve".to_string(),
            method_type: MethodType::Retrieve,
            method_on: "service".to_string(),
            operation_type: OperationType::Get,
            path: path.to_string(),
        }
    }

    fn component_id(catalog: &ComponentCatalog, name: &str) -> ComponentId {
        catalog.id(&ComponentName::new(name.to_string())).unwrap()
    }

    fn request(operation_id: super::OperationId, ident: &str) -> RequestSpec {
        RequestSpec {
            operation_id,
            ident: RustIdent::create(ident),
            path_params: Vec::new(),
            params: None,
            method_type: OperationType::Get,
            returned: RustType::string(),
            doc_comment: None,
            req_path: "/accounts/{account}".to_string(),
        }
    }

    #[test]
    fn preserves_declaration_identity_for_duplicate_endpoint_keys() {
        let components = ComponentCatalog::from_names([
            ComponentName::new("account".to_string()),
            ComponentName::new("person".to_string()),
        ])
        .unwrap();
        let account = component_id(&components, "account");
        let person = component_id(&components, "person");
        let account_ops = [operation("/v1/accounts/{account}")];
        let person_ops = [operation("/v1/accounts/{account}")];
        let mut operations = OperationCatalog::default();
        operations.add_component(account, &account_ops, |_| Ok(Vec::new())).unwrap();
        operations.add_component(person, &person_ops, |_| Ok(Vec::new())).unwrap();
        let candidates = operations.candidates(OperationSelector {
            path: "/accounts/{account}",
            method: OperationType::Get,
        });

        assert_eq!(candidates.len(), 2);
        assert_ne!(candidates[0], candidates[1]);
        assert_eq!(operations.record(candidates[0]).component, account);
        assert_eq!(operations.record(candidates[1]).component, person);
    }

    #[test]
    fn owns_generated_requests_by_operation_and_component() {
        let components = ComponentCatalog::from_names([
            ComponentName::new("account".to_string()),
            ComponentName::new("person".to_string()),
        ])
        .unwrap();
        let account = component_id(&components, "account");
        let person = component_id(&components, "person");
        let account_ops = [operation("/v1/accounts/{account}")];
        let person_ops = [operation("/v1/accounts/{account}/persons/{person}")];
        let mut operations = OperationCatalog::default();
        let mut account_operation = None;
        operations
            .add_component(account, &account_ops, |ids| {
                account_operation = Some(ids[0]);
                Ok(vec![request(ids[0], "RetrieveAccount")])
            })
            .unwrap();
        operations.add_component(person, &person_ops, |_| Ok(Vec::new())).unwrap();
        let account_operation = account_operation.unwrap();

        assert_eq!(operations.request_count(), 1);
        assert_eq!(operations.requests_for_component(account).len(), 1);
        assert!(operations.requests_for_component(person).is_empty());
        assert_eq!(
            operations.request(account_operation).unwrap().ident.as_ref(),
            "RetrieveAccount"
        );
    }
}
