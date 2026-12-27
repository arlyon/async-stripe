use super::{CatalogBuilder, ItemMetadata, RustItem};
use crate::component_catalog::{ComponentCatalog, ComponentId};
use crate::rust_object::{
    ObjectIdentity, ObjectMetadata, ObjectUsage, RustObject, Struct, StructField,
};
use crate::rust_type::RustType;
use crate::types::{ComponentName, RustIdent};

fn charge_and_customer() -> (ComponentId, ComponentId) {
    let components = ComponentCatalog::from_names(
        ["charge", "customer"].map(|name| ComponentName::new(name.to_string())),
    )
    .unwrap();
    (components.id_str("charge").unwrap(), components.id_str("customer").unwrap())
}

fn strukt(fields: Vec<StructField>) -> RustObject {
    RustObject::Struct(Struct::new(fields))
}

fn named(ident: &str) -> ItemMetadata {
    ItemMetadata::new(RustIdent::create(ident))
}

#[test]
fn nested_declarations_are_stored_before_their_parents() {
    let inline = |ident, fields| {
        RustType::Object(strukt(fields), ObjectMetadata::new(RustIdent::create(ident)))
    };
    let entry = inline("entry", vec![StructField::new("value", inline("value", vec![]))]);
    let root =
        RustType::option(inline("params", vec![StructField::new("entries", RustType::vec(entry))]));
    let mut builder = CatalogBuilder::default();
    let lowered = builder.lower_type(&root, ObjectUsage::request_param());
    let catalog = builder.finish().unwrap();
    catalog.validate_lowered_structure().unwrap();

    let idents = catalog.iter().map(|(_, item)| item.metadata.ident.to_string());
    assert_eq!(idents.collect::<Vec<_>>(), ["Value", "Entry", "Params"]);
    let params = lowered.declaration.unwrap();
    assert_eq!(lowered.typ, RustType::option(RustType::Item(params)));
    let entry = catalog.get(params).children[0];
    let definition = &catalog.get(params).object().unwrap().definition;
    assert_eq!(definition.get_struct_field("entries"), Some(&RustType::vec(RustType::Item(entry))));
    assert_eq!(catalog.get(entry).children.len(), 1);
}

#[test]
fn named_references_can_precede_their_declarations() {
    let (charge, customer) = charge_and_customer();
    let mut builder = CatalogBuilder::default();
    let fields = vec![StructField::new("customer", RustType::component(customer))];
    let charge_item = builder.declare_component(charge, &strukt(fields), named("charge"), None);
    let customer_item =
        builder.declare_component(customer, &strukt(vec![]), named("customer"), None);
    let catalog = builder.finish().unwrap();

    let definition = &catalog.get(charge_item).object().unwrap().definition;
    assert_eq!(definition.get_struct_field("customer"), Some(&RustType::Item(customer_item)));
}

#[test]
fn references_to_undeclared_names_are_rejected() {
    let (charge, customer) = charge_and_customer();
    let mut builder = CatalogBuilder::default();
    let fields = vec![StructField::new("customer", RustType::object_id(customer))];
    builder.declare_component(charge, &strukt(fields), named("charge"), None);
    let error = builder.finish().unwrap_err();
    assert!(error.to_string().contains("has no canonical item"));
}

#[test]
fn allocates_and_lowers_component_id_items() {
    let (_, customer) = charge_and_customer();
    let mut builder = CatalogBuilder::default();
    let customer_item = builder.declare_component(
        customer,
        &strukt(vec![]),
        named("customer"),
        Some(ObjectIdentity::IdType(RustType::object_id(customer))),
    );
    let customer_id = builder.declare_id(customer, RustIdent::create("customer_id"));
    let mut catalog = builder.finish().unwrap();
    catalog.validate_lowered_structure().unwrap();
    catalog.infer_item_properties().unwrap();

    let identity = &catalog.get(customer_item).object().unwrap().identity;
    assert_eq!(
        identity.as_ref().and_then(ObjectIdentity::id_type),
        Some(&RustType::Item(customer_id))
    );
    assert!(matches!(catalog.get(customer_id).item, RustItem::IdNewtype));
    assert!(!catalog.properties(customer_id).is_copy);
    assert!(catalog.properties(customer_id).is_eq);
}

#[test]
fn analyzes_properties_across_item_cycles() {
    let (charge, customer) = charge_and_customer();
    let mut builder = CatalogBuilder::default();
    let fields = vec![StructField::new("customer", RustType::component(customer))];
    let charge_item = builder.declare_component(charge, &strukt(fields), named("charge"), None);
    let fields = vec![StructField::new("charges", RustType::vec(RustType::component(charge)))];
    let customer_item =
        builder.declare_component(customer, &strukt(fields), named("customer"), None);
    let mut catalog = builder.finish().unwrap();
    catalog.validate_lowered_structure().unwrap();
    catalog.infer_item_properties().unwrap();

    for item in [charge_item, customer_item] {
        assert!(!catalog.properties(item).is_copy);
        assert!(catalog.properties(item).is_eq);
    }
}
