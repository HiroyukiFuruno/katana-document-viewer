use super::setup::*;

#[test]
fn worker_entrypoint_rejects_malformed_invocations_before_sandboxing() {
    let absolute = std::env::temp_dir();
    let office_cases = [
        vec![OsString::from("worker")],
        vec![
            OsString::from("worker"),
            OsString::from("relative"),
            OsString::from("docx"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            absolute.as_os_str().to_owned(),
            OsString::from("unknown"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            absolute.as_os_str().to_owned(),
            OsString::from("docx"),
            OsString::from("invalid"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            absolute.as_os_str().to_owned(),
            OsString::from("docx"),
            OsString::from("0"),
            OsString::from("1"),
            OsString::from("1"),
        ],
    ];
    for arguments in office_cases {
        assert_eq!(64, OfficeWorkerEntrypoint::run(arguments));
    }

    let spreadsheet_cases = [
        vec![OsString::from("worker"), OsString::from("--spreadsheet")],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            OsString::from("relative"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            absolute.as_os_str().to_owned(),
            OsString::from("invalid"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            absolute.as_os_str().to_owned(),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("0"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            absolute.as_os_str().to_owned(),
            OsString::from("0"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            absolute.as_os_str().to_owned(),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("invalid"),
            OsString::from("1"),
            OsString::from("1"),
        ],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            absolute.as_os_str().to_owned(),
        ],
        vec![
            OsString::from("worker"),
            OsString::from("--spreadsheet"),
            absolute.as_os_str().to_owned(),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("1"),
            OsString::from("extra"),
        ],
    ];
    for arguments in spreadsheet_cases {
        assert_eq!(64, OfficeWorkerEntrypoint::run(arguments));
    }

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;

        assert_eq!(
            64,
            OfficeWorkerEntrypoint::run(vec![
                OsString::from("worker"),
                OsString::from("--spreadsheet"),
                absolute.as_os_str().to_owned(),
                OsString::from_vec(vec![0xff]),
                OsString::from("1"),
                OsString::from("1"),
                OsString::from("1"),
                OsString::from("1"),
            ])
        );
    }
}
