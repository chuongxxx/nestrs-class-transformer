use class_transformer::{
    ClassTransformOptions, Exclude, ExcludeOptions, Expose, ExposeOptions, Transform,
    TransformOptions, TransformationType, Type, TypeOptions, deserializeArray,
    plainToInstanceArray, transform_operation_executor::TransformOperationExecutor,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Once};

const DTO: &str = "oracle.TemplateDto";
const DEFAULT: &str = "oracle.DefaultDto";
static METADATA: Once = Once::new();

fn register() {
    METADATA.call_once(|| {
        Expose(
            DTO,
            Some("label"),
            ExposeOptions {
                name: Some("displayName".to_string()),
                ..Default::default()
            },
        );
        for (property, kind) in [("count", "Number"), ("live", "Boolean"), ("code", "String")] {
            Expose(DTO, Some(property), ExposeOptions::default());
            Type(
                DTO,
                property,
                Some(kind),
                None,
                TypeOptions::default(),
                None,
            );
        }
        Exclude(DTO, Some("privateField"), ExcludeOptions::default());
        Expose(DTO, Some("tag"), ExposeOptions::default());
        Expose(
            DTO,
            Some("staff"),
            ExposeOptions {
                groups: Some(vec!["staff".into()]),
                ..Default::default()
            },
        );
        Transform(
            DTO,
            "tag",
            Arc::new(|params| match params.value {
                Value::String(value) => Value::String(value.to_uppercase()),
                other => other,
            }),
            TransformOptions {
                groups: Some(vec!["staff".into()]),
                ..Default::default()
            },
        );
        Expose(DEFAULT, Some("count"), ExposeOptions::default());
        Type(
            DEFAULT,
            "count",
            Some("Number"),
            None,
            TypeOptions::default(),
            Some(json!(7)),
        );
    });
}

#[derive(Deserialize)]
struct Fixture {
    kind: String,
    value: Value,
    options: FixtureOptions,
    expected: Value,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FixtureOptions {
    exclude_extraneous_values: bool,
    expose_unset_fields: bool,
    #[serde(default)]
    expose_default_values: bool,
    groups: Option<Vec<String>>,
}

#[test]
fn dto_behavior_matches_class_transformer_0_5_1() {
    register();
    let cases: Vec<Fixture> =
        serde_json::from_str(include_str!("fixtures/class-transformer-0.5.1.json")).unwrap();
    assert!(cases.len() >= 40);
    for case in cases {
        let direction = if case.kind == "output" {
            TransformationType::CLASS_TO_PLAIN
        } else {
            TransformationType::PLAIN_TO_CLASS
        };
        let target = if case.kind == "defaults" {
            DEFAULT
        } else {
            DTO
        };
        let options = ClassTransformOptions {
            excludeExtraneousValues: case.options.exclude_extraneous_values,
            exposeUnsetFields: case.options.expose_unset_fields,
            exposeDefaultValues: case.options.expose_default_values,
            groups: case.options.groups,
            ..Default::default()
        };
        let result = TransformOperationExecutor::new(direction, options).transform(
            None,
            case.value.clone(),
            Some(target),
            None,
            false,
            0,
        );
        assert_eq!(
            result, case.expected,
            "case: {} input: {}",
            case.kind, case.value
        );
    }
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
struct Row {
    label: String,
    order: u16,
}

#[test]
fn array_deserialization_uses_element_metadata_and_integer_types() {
    let target = std::any::type_name::<Row>();
    Expose(
        target,
        Some("label"),
        ExposeOptions {
            name: Some("displayName".into()),
            ..Default::default()
        },
    );
    Type(
        target,
        "order",
        Some("Number"),
        None,
        TypeOptions::default(),
        None,
    );
    let value = json!([{"displayName":"one","order":"1"},{"displayName":"two","order":" 2 "}]);
    let expected = vec![
        Row {
            label: "one".into(),
            order: 1,
        },
        Row {
            label: "two".into(),
            order: 2,
        },
    ];
    assert_eq!(
        plainToInstanceArray::<Row>(value.clone(), None).unwrap(),
        expected
    );
    assert_eq!(
        deserializeArray::<Row>(&value.to_string(), None).unwrap(),
        expected
    );
    assert!(
        plainToInstanceArray::<Row>(json!({"displayName":"no array","order":2}), None).is_err()
    );
}
