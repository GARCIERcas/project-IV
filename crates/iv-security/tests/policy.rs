use iv_security::path::{identifier, relative};
use iv_security::policy::{check, Capability::*, Policy, Request::*};
use std::num::NonZeroU64;

#[test]
fn rejects_windows_aliases_and_ambiguous_names() {
    for bad in [
        "",
        "/",
        "/bin",
        "a/",
        "a//b",
        "..",
        "a/../b",
        "a/./b",
        "x:y",
        "c:/a",
        r"\\server\share",
        r"\\?\c:\a",
        r"\\.\nul",
        r"a\b/c",
        "aux.dat",
        "con",
        "com1.tar.gz",
        "lpt9",
        "nul",
        "PRN",
        "foo.",
        "foo ",
        "x\0y",
        "ﬁle",
        "com¹",
        "short~1",
        "x/.. /a",
        "a/b:stream",
        "e\u{301}",
        "a%2fb",
    ] {
        assert!(relative(bad).is_err(), "{bad:?}");
    }
    assert!(relative("bin/iv-probe.exe").is_ok());
    assert!(relative(&"a".repeat(65)).is_err());
    assert!(relative(&"a/".repeat(121)).is_err());
    for bad in ["0", "Ab", "nul", "a/b", "a.", "a-", "a_b"] {
        assert!(identifier(bad).is_err());
    }
}

#[test]
fn default_deny_and_exact_scope() {
    let id = NonZeroU64::new(1).unwrap();
    let req = Scoped(Ipc, id);
    assert!(check(None, req).is_err());
    assert!(check(Some(&Policy::default()), req).is_err());
    assert!(Policy::new(&[(Ipc, 0)]).is_err());
    assert!(Policy::new(&[(Ipc, 1), (Ipc, 1)]).is_err());
    assert!(Policy::new(&[(Ipc, 1); 65]).is_err());
    let policy = Policy::new(&[(Ipc, 1)]).unwrap();
    assert_eq!(check(Some(&policy), req), Ok(()));
    assert!(check(Some(&policy), Scoped(Ipc, NonZeroU64::new(2).unwrap())).is_err());
    for request in [Network, Execute, Elevate, OtherProcess, ArbitraryFile] {
        assert!(check(Some(&policy), request).is_err());
    }
}

#[test]
fn scoped_privileges_stay_off_even_if_listed() {
    for cap in [
        ReadContent,
        ReadRuntime,
        WriteConfig,
        WriteSave,
        WriteCache,
        SessionTemp,
        Device,
    ] {
        let p = Policy::new(&[(cap, 1)]).unwrap();
        assert!(check(Some(&p), Scoped(cap, NonZeroU64::new(1).unwrap())).is_err());
    }
}
