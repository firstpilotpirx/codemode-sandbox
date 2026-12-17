use super::{CallErrorKindEnum, FunctionCallError, SourceKind, call_error_from, kind_from};

#[test]
fn every_kind_keeps_its_meaning() {
    let kinds = [
        SourceKind::Settings,
        SourceKind::UnknownFunction,
        SourceKind::InvalidArguments,
        SourceKind::SourceUnavailable,
        SourceKind::SourceTimeout,
        SourceKind::SourceError,
    ];

    assert_eq!(
        kinds.map(kind_from),
        [
            CallErrorKindEnum::Settings,
            CallErrorKindEnum::UnknownFunction,
            CallErrorKindEnum::BadRequest,
            CallErrorKindEnum::SourceUnavailable,
            CallErrorKindEnum::NoAnswer,
            CallErrorKindEnum::Refused,
        ]
    );
}

#[test]
fn the_words_of_the_source_stay() {
    let error = call_error_from(FunctionCallError {
        kind: SourceKind::SourceError,
        function: "github.fail".to_owned(),
        message: "no".to_owned(),
    });

    assert_eq!(error.to_string(), "github.fail: no");
}
