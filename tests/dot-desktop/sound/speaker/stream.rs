use super::*;

#[test]
fn underruns_and_rerouted_outputs_are_routine() {
    assert!(is_routine(ErrorKind::Xrun));
    assert!(is_routine(ErrorKind::DeviceChanged));
}

#[test]
fn a_lost_or_refused_output_is_not_routine() {
    for kind in [
        ErrorKind::DeviceNotAvailable,
        ErrorKind::StreamInvalidated,
        ErrorKind::PermissionDenied,
        ErrorKind::BackendError,
    ] {
        assert!(!is_routine(kind), "{kind:?}");
    }
}
