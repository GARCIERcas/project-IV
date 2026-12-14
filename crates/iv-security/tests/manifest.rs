use iv_security::manifest::{parse, validate, Error, Reviewed, MAX_BYTES};

const GOOD: &str = include_str!("fixtures/review.ivm");
const EDGES: &[(&str, &str)] = &[("probe", "helper")];

fn review(text: &str) -> Result<Reviewed<'_>, Error> {
    validate(parse(text.as_bytes())?, 100, 7, EDGES)
}

#[test]
fn positive_control_preserves_exact_bytes() {
    let result = review(GOOD).unwrap();
    assert_eq!(result.identity(), ("lab-one", 7, "offline-one"));
    assert_eq!(result.payload(), GOOD.as_bytes());
    assert_eq!(result.components().len(), 2);
    assert_eq!(result.components()[1].capabilities.len(), 2);
}

#[test]
fn reject_each_missing_or_repeated_field() {
    let lines: Vec<_> = GOOD.split_inclusive('\n').collect();
    for (index, line) in lines.iter().enumerate() {
        for replacement in [String::new(), line.repeat(2), "unknown=x\n".to_owned()] {
            let mut mutated = lines.clone();
            mutated[index] = &replacement;
            assert!(review(&mutated.concat()).is_err(), "{line}");
        }
    }
    assert!(review(&format!("{GOOD}extra=1\n")).is_err());
    let helper = GOOD
        .split_once("id=helper")
        .unwrap()
        .1
        .split_once("id=probe")
        .unwrap()
        .0;
    let duplicate = GOOD.replace("id=probe", &format!("id=helper{helper}id=probe"));
    assert_eq!(review(&duplicate).unwrap_err(), Error::Duplicate);
}

#[test]
fn reject_encoding_and_size_violations() {
    assert_eq!(parse(&vec![b'a'; MAX_BYTES + 1]).unwrap_err(), Error::Size);
    for bytes in [&b"\xff\n"[..], b"\0\n", b"\r\n", GOOD.trim_end().as_bytes()] {
        assert_eq!(parse(bytes).unwrap_err(), Error::Encoding);
    }
    for end in 0..GOOD.len() {
        assert!(parse(&GOOD.as_bytes()[..end])
            .and_then(|p| validate(p, 100, 7, EDGES))
            .is_err());
    }
}

#[test]
fn reject_bad_values() {
    for (old, bad) in [
        ("schema=1", "schema=2"),
        ("version=1.0.0", "version=1.0.*"),
        ("version=1.0.0", "version=1.00.0"),
        ("x86_64", "arm64"),
        ("bin/helper", "../helper"),
        ("bin/helper.dll", "bin/probe.exe"),
        ("read-content", "network"),
        ("ipc,read-content", "ipc,ipc"),
        ("ipc,read-content", "read-content,ipc"),
        ("requires=helper", "requires=helper,helper"),
        ("publisher=lab", "publisher="),
        ("key=offline-one", "key=../../other"),
        ("generation=7", "generation=07"),
        ("from=100", "from=18446744073709551616"),
    ] {
        assert!(review(&GOOD.replacen(old, bad, 1)).is_err(), "{bad}");
    }
    for bad in [
        "0".repeat(63),
        "b".repeat(65),
        "A".repeat(64),
        "z".repeat(64),
    ] {
        assert_eq!(
            review(&GOOD.replace(&"a".repeat(64), &bad)).unwrap_err(),
            Error::Digest
        );
    }
}

#[test]
fn reject_outside_window_and_rollback() {
    for time in [99, 200, 201] {
        let parsed = parse(GOOD.as_bytes()).unwrap();
        assert_eq!(validate(parsed, time, 7, EDGES).unwrap_err(), Error::Time);
    }
    for floor in [0, 8] {
        let parsed = parse(GOOD.as_bytes()).unwrap();
        assert_eq!(
            validate(parsed, 150, floor, EDGES).unwrap_err(),
            Error::Rollback
        );
    }
}

#[test]
fn dependency_closure_requires_external_edges_and_single_root() {
    let changed = GOOD.replace("requires=helper", "requires=other");
    assert_eq!(review(&changed).unwrap_err(), Error::MissingDependency);
    let disconnected = GOOD.replace("requires=helper", "requires=-");
    assert_eq!(review(&disconnected).unwrap_err(), Error::Relationship);
    let parsed = parse(GOOD.as_bytes()).unwrap();
    assert_eq!(
        validate(parsed, 150, 7, &[]).unwrap_err(),
        Error::Relationship
    );
    let cyclic = GOOD.replace("requires=-", "requires=probe");
    let both = &[("probe", "helper"), ("helper", "probe")];
    let parsed = parse(cyclic.as_bytes()).unwrap();
    assert_eq!(validate(parsed, 150, 7, both).unwrap_err(), Error::Cycle);
}

#[test]
fn offline_snapshot_rejects_replacement_rotation_and_staleness() {
    use iv_security::checkpoint::{compare, Mismatch, Snapshot};

    let result = review(GOOD).unwrap();
    let mut snapshot = Snapshot {
        from: 101,
        until: 250,
        active_key: "offline-one",
        revoked_keys: &[],
        release: "lab-one",
        generation: 7,
        payload: GOOD.as_bytes(),
    };
    assert_eq!(compare(&result, None, 150), Err(Mismatch::Missing));
    assert_eq!(compare(&result, Some(&snapshot), 150), Ok(()));
    for now in [100, 200, 250] {
        assert_eq!(compare(&result, Some(&snapshot), now), Err(Mismatch::Stale));
    }
    let altered = GOOD.replace("source=attestation-b", "source=attestation-c");
    let other = review(&altered).unwrap();
    assert_eq!(
        compare(&other, Some(&snapshot), 150),
        Err(Mismatch::Payload)
    );
    snapshot.generation = 8;
    assert_eq!(
        compare(&result, Some(&snapshot), 150),
        Err(Mismatch::Generation)
    );
    snapshot.generation = 7;
    snapshot.release = "other";
    assert_eq!(
        compare(&result, Some(&snapshot), 150),
        Err(Mismatch::Release)
    );
    snapshot.release = "lab-one";
    snapshot.active_key = "rotated";
    assert_eq!(compare(&result, Some(&snapshot), 150), Err(Mismatch::Key));
    snapshot.revoked_keys = &["offline-one"];
    assert_eq!(
        compare(&result, Some(&snapshot), 150),
        Err(Mismatch::Revoked)
    );
}

#[test]
fn malformed_revocation_record_must_not_silently_allow_the_key() {
    use iv_security::checkpoint::{compare, Snapshot};
    let reviewed = review(GOOD).unwrap();
    for revoked_keys in [
        &["offline-one "][..],
        &["OFFLINE-ONE"],
        &["old", "old"],
        &[""],
    ] {
        let snapshot = Snapshot {
            from: 100,
            until: 200,
            active_key: "offline-one",
            revoked_keys,
            release: "lab-one",
            generation: 7,
            payload: GOOD.as_bytes(),
        };
        assert!(compare(&reviewed, Some(&snapshot), 120).is_err());
    }
}

#[test]
fn invalid_local_edge_policy_is_denied_even_if_unused() {
    let bad = &[("probe", "helper"), ("helper", "bad/path")];
    assert!(validate(parse(GOOD.as_bytes()).unwrap(), 120, 7, bad).is_err());
}
