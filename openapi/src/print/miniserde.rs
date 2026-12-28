use std::fmt::Write;

use indoc::{formatdoc, writedoc};

use super::FilePrinter;
use crate::api::{ComponentUnion, Field};
use crate::names::field_ident;
use crate::types::RustIdent;

impl FilePrinter<'_> {
    pub(super) fn component_union_deserialize(
        &self,
        ident: &RustIdent,
        union: &ComponentUnion,
    ) -> String {
        let builder_name = RustIdent::joined(ident, "Builder");
        let inner_builder_type = match union {
            ComponentUnion::MaybeDeleted { .. } => "MaybeDeletedBuilderInner",
            ComponentUnion::Tagged(_) => "ObjectBuilderInner",
        };
        let inner = build_inner(ident, &builder_name, union, self);
        formatdoc! {
            r#"
        #[derive(Default)]
        pub struct {builder_name} {{
            inner: stripe_types::miniserde_helpers::{inner_builder_type},
        }}

        const _: () = {{
            use miniserde::de::{{Map, Visitor}};
            use miniserde::{{make_place, Deserialize, Result}};
            use stripe_types::MapBuilder;
            use miniserde::json::Value;
            use super::*;
            use stripe_types::miniserde_helpers::FromValueOpt;

            make_place!(Place);

            {inner}
        }};
        "#
        }
    }
}

fn take_out_inner(ident: &RustIdent, union: &ComponentUnion, printer: &FilePrinter<'_>) -> String {
    match union {
        ComponentUnion::MaybeDeleted { base, deleted } => {
            let deleted_name = printer.component_name(*deleted);
            let base_name = printer.component_name(*base);
            formatdoc! {r#"
            let (deleted, o) = self.inner.finish_inner()?;
            Some(if deleted {{
                {ident}::{deleted_name}(FromValueOpt::from_value(Value::Object(o))?)
            }} else {{
                {ident}::{base_name}(FromValueOpt::from_value(Value::Object(o))?)
            }})
            "#}
        }
        ComponentUnion::Tagged(_) => {
            formatdoc! {r#"
            let (k, o) = self.inner.finish_inner()?;
            {ident}::construct(&k, o)
            "#

            }
        }
    }
}

fn build_inner(
    ident: &RustIdent,
    builder_name: &RustIdent,
    union: &ComponentUnion,
    printer: &FilePrinter<'_>,
) -> String {
    let take_out_func_inner = take_out_inner(ident, union, printer);
    let mut out = formatdoc! {r#"
    struct Builder<'a> {{
        out: &'a mut Option<{ident}>,
        builder: {builder_name},
    }}


    impl Deserialize for {ident} {{
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {{
           Place::new(out)
        }}
    }}

    impl Visitor for Place<{ident}> {{
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {{
            Ok(Box::new(Builder {{
                out: &mut self.out,
                builder: Default::default(),
            }}))
        }}
    }}

    impl Map for Builder<'_> {{
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {{
            self.builder.key(k)
        }}

        fn finish(&mut self) -> Result<()> {{
            *self.out = Some(self.builder.take_out().ok_or(miniserde::Error)?);
            Ok(())
        }}
    }}

    impl MapBuilder for {builder_name} {{
        type Out = {ident};
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {{
            self.inner.key_inner(k)
        }}

        fn deser_default() -> Self {{
            Self::default()
        }}

        fn take_out(&mut self) -> Option<Self::Out> {{
            {take_out_func_inner}
        }}
    }}

    impl stripe_types::ObjectDeser for {ident} {{
        type Builder = {builder_name};
    }}
    "#
    };
    if let ComponentUnion::Tagged(members) = union {
        let mut cons_inner = String::new();
        for (obj_discr, component) in members {
            let name = printer.component_name(*component);
            let _ = writeln!(
                cons_inner,
                r#""{obj_discr}" => Self::{name}(FromValueOpt::from_value(Value::Object(o))?),"#
            );
        }
        let _ = writedoc!(
            out,
            r#"
        impl {ident} {{
            fn construct(key: &str, o: miniserde::json::Object) -> Option<Self> {{
                Some(match key {{
                    {cons_inner}
                    _ => {{
                        tracing::warn!("Unknown object type '{{}}' for enum '{{}}'", key, "{ident}");
                        return None;
                    }}
                }})
            }}
        }}

        impl FromValueOpt for {ident} {{
           fn from_value(v: Value) -> Option<Self> {{
               let (typ, obj) = stripe_types::miniserde_helpers::extract_object_discr(v)?;
               Self::construct(&typ, obj)
           }}
        }}
        "#
        );
    }
    out
}

impl FilePrinter<'_> {
    pub(super) fn write_struct_deserialize(
        &self,
        ident: &RustIdent,
        fields: &[Field],
        out: &mut String,
    ) {
        let builder_name = RustIdent::joined(ident, "Builder");
        let mut builder_inner = String::new();
        for field in fields {
            let f_name = field_ident(&field.wire_name);
            let printable = self.field_type(field);
            let _ = writeln!(builder_inner, "{f_name}: Option<{printable}>,");
        }

        let inner = miniserde_struct_inner(ident, &builder_name, fields, self);
        let _ = writedoc! {
            out,
            r#"
        #[doc(hidden)]
        pub struct {builder_name} {{
            {builder_inner}
        }}

        #[allow(unused_variables, irrefutable_let_patterns, clippy::let_unit_value, clippy::match_single_binding, clippy::single_match)]
        const _: () = {{
            use miniserde::de::{{Map, Visitor}};
            use miniserde::json::Value;
            use miniserde::{{make_place, Deserialize, Result}};
            use stripe_types::{{MapBuilder, ObjectDeser}};
            use stripe_types::miniserde_helpers::FromValueOpt;

            make_place!(Place);

            {inner}
        }};
        "#
        };
    }
}

fn miniserde_struct_inner(
    ident: &RustIdent,
    builder_name: &RustIdent,
    fields: &[Field],
    printer: &FilePrinter<'_>,
) -> String {
    let mut key_inner = String::new();
    let mut builder_new_inner = String::new();
    let mut from_obj_inner = String::new();

    let mut take_out_left = String::new();
    let mut take_out_right = String::new();
    for field in fields {
        let f_name = field_ident(&field.wire_name);
        let wire_name = &field.wire_name;

        let _ = write!(
            key_inner,
            r#"
            "{wire_name}" => Deserialize::begin(&mut self.{f_name}),"#
        );
        let _ = write!(
            from_obj_inner,
            r#"
            "{wire_name}" => b.{f_name} = FromValueOpt::from_value(v),"#
        );
        let is_copy =
            printer.model.analysis.type_traits(&field.typ, &printer.model.representation).copy;

        let _ = writeln!(take_out_left, "Some({f_name}),");
        // For types which implement `Copy`, we don't need to call `.take()`. Does not affect
        // behavior, but helps a bit according to `llvm-lines` and binary size, so may as well since
        // unnecessary `take()` is not optimized out
        let take = if is_copy { "" } else { ".take()" };
        let _ = writeln!(take_out_right, "self.{f_name}{take},");

        // NB: matches miniserde::Deserialize::default(), but generates smaller artifacts. `None` vs `Some(None)`
        // is how missing required values are detected
        let builder_default = if field.is_optional() { "Some(None)" } else { "None" };
        let _ = writeln!(builder_new_inner, "{f_name}: {builder_default},");
    }

    let comma_sep_fields =
        fields.iter().map(|f| field_ident(&f.wire_name)).collect::<Vec<_>>().join(",");

    formatdoc! {r#"
    impl Deserialize for {ident} {{
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {{
           Place::new(out)
        }}
    }}

    struct Builder<'a> {{
        out: &'a mut Option<{ident}>,
        builder: {builder_name},
    }}

    impl Visitor for Place<{ident}> {{
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {{
            Ok(Box::new(Builder {{
                out: &mut self.out,
                builder: {builder_name}::deser_default(),
            }}))
        }}
    }}

    impl MapBuilder for {builder_name} {{
        type Out = {ident};
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {{
            Ok(match k {{{key_inner}
                _ => <dyn Visitor>::ignore(),
            }})
        }}

        fn deser_default() -> Self {{
            Self {{ {builder_new_inner} }}
        }}

        fn take_out(&mut self) -> Option<Self::Out> {{
            let ({take_out_left}) = ({take_out_right}) else {{
                return None;
            }};
            Some(Self::Out {{ {comma_sep_fields} }})
        }}
    }}

    impl Map for Builder<'_> {{
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {{
            self.builder.key(k)
        }}

        fn finish(&mut self) -> Result<()> {{
            *self.out = Some(self.builder.take_out().ok_or(miniserde::Error)?);
            Ok(())
        }}
    }}

    impl ObjectDeser for {ident} {{
        type Builder = {builder_name};
    }}

    impl FromValueOpt for {ident} {{
        fn from_value(v: Value) -> Option<Self> {{
            let Value::Object(obj) = v else {{
                return None;
            }};
            let mut b = {builder_name}::deser_default();
            for (k, v) in obj {{
                match k.as_str() {{{from_obj_inner}
                    _ => {{}}
                }}
            }}
            b.take_out()
        }}
    }}
    "#
    }
}
