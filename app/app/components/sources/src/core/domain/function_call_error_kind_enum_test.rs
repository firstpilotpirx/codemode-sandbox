use super::FunctionCallErrorKindEnum;

#[test]
fn every_kind_has_its_own_name() {
    let names = [
        FunctionCallErrorKindEnum::Settings,
        FunctionCallErrorKindEnum::UnknownFunction,
        FunctionCallErrorKindEnum::InvalidArguments,
        FunctionCallErrorKindEnum::SourceUnavailable,
        FunctionCallErrorKindEnum::SourceTimeout,
        FunctionCallErrorKindEnum::SourceError,
    ]
    .map(FunctionCallErrorKindEnum::as_str);

    assert_eq!(
        names,
        [
            "settings",
            "unknown_function",
            "invalid_arguments",
            "source_unavailable",
            "source_timeout",
            "source_error"
        ]
    );
}
