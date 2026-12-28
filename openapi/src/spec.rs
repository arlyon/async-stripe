use anyhow::Context;
use indexmap::IndexMap;
use openapiv3::{
    Components, ObjectType, OpenAPI, Operation, PathItem, ReferenceOr, Response, Schema,
    SchemaKind, StatusCode, Type,
};

use crate::api::HttpMethod;
use crate::types::ComponentName;

#[derive(Debug, Clone)]
pub struct Spec(OpenAPI);

impl Spec {
    pub fn new(spec: OpenAPI) -> Self {
        Self(spec)
    }

    pub fn version(&self) -> &str {
        self.0.info.version.as_str()
    }

    fn components(&self) -> &Components {
        self.0.components.as_ref().expect("Spec did not contain `components`!")
    }

    pub fn get_component_schema(&self, path: &ComponentName) -> &Schema {
        let schema_or_ref =
            &self.components().schemas.get(path.as_ref()).expect("Schema not found");
        schema_or_ref.as_item().expect("Expected top level component to be an item")
    }

    pub fn component_schemas(&self) -> &IndexMap<String, ReferenceOr<Schema>> {
        &self.components().schemas
    }

    pub fn get_request(&self, path: &str) -> Option<&ReferenceOr<PathItem>> {
        self.0.paths.paths.get(path)
    }

    pub fn get_request_operation(&self, path: &str, op: HttpMethod) -> Option<&Operation> {
        let item = self.get_request(path)?.as_item()?;
        match op {
            HttpMethod::Get => &item.get,
            HttpMethod::Post => &item.post,
            HttpMethod::Delete => &item.delete,
        }
        .as_ref()
    }
}

pub fn as_object_type(schema: &Schema) -> Option<&ObjectType> {
    match &schema.schema_kind {
        SchemaKind::Type(Type::Object(obj)) => Some(obj),
        _ => None,
    }
}

pub fn as_object_properties(
    schema: &Schema,
) -> Option<&IndexMap<String, ReferenceOr<Box<Schema>>>> {
    Some(&as_object_type(schema)?.properties)
}

pub fn as_enum_strings(schema: &Schema) -> Option<Vec<String>> {
    match &schema.schema_kind {
        SchemaKind::Type(Type::String(typ)) => {
            let variants = typ.enumeration.clone().into_iter().flatten().collect::<Vec<_>>();
            if variants.is_empty() { None } else { Some(variants) }
        }
        _ => None,
    }
}

pub fn is_enum_with_just_empty_string(item: &ReferenceOr<Schema>) -> bool {
    let ReferenceOr::Item(item) = item else { return false };
    let Some(enum_strings) = as_enum_strings(item) else { return false };
    enum_strings.len() == 1 && enum_strings.first().unwrap().is_empty()
}

/// Untyped equivalent: `schema["enum"][0]`
pub fn as_first_enum_value(schema: &Schema) -> Option<String> {
    as_enum_strings(schema)?.first().cloned()
}

/// Untyped equivalent:`schema["properties"]["object"]["enum"][0].as_str()`
pub fn as_object_enum_name(schema: &Schema) -> Option<String> {
    as_first_enum_value(as_object_properties(schema)?.get("object")?.as_item()?)
}

/// Untyped equivalent:`obj["properties"]["data"]["items"]`
pub fn as_data_array_item(obj: &ObjectType) -> Option<&ReferenceOr<Box<Schema>>> {
    let schema = obj.properties.get("data")?.as_item()?;
    if let SchemaKind::Type(Type::Array(typ)) = &schema.schema_kind {
        typ.items.as_ref()
    } else {
        None
    }
}

pub fn get_ok_response(operation: &Operation) -> Option<&ReferenceOr<Response>> {
    operation.responses.responses.get(&StatusCode::Code(200))
}

pub fn get_ok_response_schema(operation: &Operation) -> Option<&ReferenceOr<Schema>> {
    let resp = get_ok_response(operation)?.as_item()?;
    resp.content.get("application/json")?.schema.as_ref()
}

/// The parameters in a request's body, if it has any.
pub fn get_request_form_parameters(
    operation: &Operation,
) -> anyhow::Result<Option<&ReferenceOr<Schema>>> {
    let Some(body) = &operation.request_body else { return Ok(None) };
    let schema = body
        .as_item()
        .and_then(|body| body.content.get("application/x-www-form-urlencoded"))
        .and_then(|content| content.schema.as_ref())
        .context("expected the request body to be a form")?;
    let is_empty = schema
        .as_item()
        .and_then(as_object_type)
        .is_some_and(|object| object.properties.is_empty());
    Ok((!is_empty).then_some(schema))
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ExpansionResources {
    #[serde(rename = "oneOf")]
    pub one_of: Vec<PathRef>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PathRef {
    #[serde(rename = "$ref")]
    pub reference: String,
}

impl ExpansionResources {
    pub fn not_deleted(&self) -> impl Iterator<Item = &str> {
        self.one_of
            .iter()
            .map(|path| path.reference.as_str())
            .filter(|reference| !reference.starts_with("#/components/schemas/deleted_"))
    }
}
